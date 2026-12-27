use std::collections::BTreeMap;
use rayon::prelude::*;
use opencw_assets::{Assets,Province,Result};
use opencw_parser::{Entry,Value};
#[derive(Debug)] pub struct State {pub id:u32,pub provinces:Vec<u32>,pub owner:Option<String>}
pub struct World {pub provinces:BTreeMap<u32,Province>,pub states:BTreeMap<u32,State>,pub province_state:BTreeMap<u32,u32>,pub countries:BTreeMap<String,String>,pub country_colors:BTreeMap<String,[u8;3]>,pub localization:BTreeMap<String,String>,pub localization_ru:BTreeMap<String,String>,pub strategic_regions:BTreeMap<u32,Vec<u32>>,pub victory_points:BTreeMap<u32,u32>,pub adjacencies:Vec<opencw_assets::Adjacency>,pub ideologies:BTreeMap<String,String>,pub neighbors:BTreeMap<u32,Vec<u32>>}
fn get<'a>(e:&'a [Entry],k:&str)->Option<&'a Value>{e.iter().find(|x|x.key.as_deref()==Some(k)).map(|x|&x.value)}
fn block(v:Option<&Value>)->Option<&[Entry]>{match v {Some(Value::Block(b))=>Some(b),_=>None}}
fn atom(v:Option<&Value>)->Option<&str>{match v{Some(Value::Atom(a))=>Some(a),_=>None}}
fn bad(s:&str)->std::io::Error{std::io::Error::new(std::io::ErrorKind::InvalidData,s)}
fn rgb_color(v:Option<&Value>)->Option<[u8;3]>{
 let entries=block(v)?;
 if let Some(space)=atom(get(entries,"__color_space")){if space!="rgb"{return None;}}
 let values:Vec<u8>=entries.iter().filter(|e|e.key.is_none()).map(|e|atom(Some(&e.value))?.parse().ok()).collect::<Option<Vec<_>>>()?;
 values.try_into().ok()
}
fn history_owner(history:&[Entry],date:(u32,u32,u32))->Option<String>{
 let mut owner=atom(get(history,"owner")).map(str::to_owned);
 let mut dated=Vec::new();
 for e in history{
  let Some(key)=e.key.as_deref() else{continue};
  let parts:Vec<_>=key.split('.').filter_map(|s|s.parse::<u32>().ok()).collect();
  if let [y,m,d]=parts.as_slice(){if (*y,*m,*d)<=date{dated.push(((*y,*m,*d),&e.value));}}
 }
 dated.sort_by_key(|e|e.0);
 for (_,v) in dated{if let Some(tag)=block(Some(v)).and_then(|b|atom(get(b,"owner"))){owner=Some(tag.to_owned());}}
 owner
}
impl World {
 pub fn load(a:&Assets)->Result<Self>{Self::load_with_progress(a,|_,_|{})}
 pub fn load_with_progress<F:FnMut(&'static str,f32)>(a:&Assets,progress:F)->Result<Self>{Self::load_at(a,(1936,1,1),progress)}
 pub fn load_at<F:FnMut(&'static str,f32)>(a:&Assets,date:(u32,u32,u32),mut progress:F)->Result<Self>{
 progress("Reading province definitions",0.05);
 let provinces:BTreeMap<_,_>=a.provinces()?.into_iter().map(|p|(p.id,p)).collect();
 progress("Loading localization",0.18);
 let mut victory_points=BTreeMap::new();let mut strategic_regions=BTreeMap::new();let mut states=BTreeMap::new();let mut province_state=BTreeMap::new();let mut countries=BTreeMap::new();let mut country_colors=BTreeMap::new();let localization=a.localization("english")?;let localization_ru=a.localization("russian").unwrap_or_default();
 progress("Loading country tags",0.32);
 for (_,entries) in a.scripts("common/country_tags")? {for e in entries {if let (Some(k),Value::Atom(v))=(e.key,e.value){countries.insert(k,v);}}}
 progress("Loading country definitions",0.48);
 for (path,entries) in a.scripts("common/countries")? {
 let file=path.file_name().and_then(|x|x.to_str()).unwrap_or("");
 let tag=countries.iter().find(|(_,mapped)| mapped.ends_with(file)).map(|(tag,_)|tag.clone());
 if let Some(tag)=tag {if let Some(rgb)=rgb_color(get(&entries,"color")){country_colors.insert(tag,rgb);}}
 if file.eq_ignore_ascii_case("colors.txt"){
 for e in &entries{if let (Some(tag),Some(b))=(e.key.as_ref(),block(Some(&e.value))){if let Some(rgb)=rgb_color(get(b,"color")){country_colors.insert(tag.clone(),rgb);}}}
 }
 }
 progress("Loading state history",0.68);
 for (_,entries) in a.scripts("history/states")? {
 let s=block(get(&entries,"state")).ok_or_else(||bad("missing state block"))?;
 let id=atom(get(s,"id")).ok_or_else(||bad("missing state id"))?.parse::<u32>()?;
 let owner=block(get(s,"history")).and_then(|h|history_owner(h,date));
 if let Some(history)=block(get(s,"history")){for e in history.iter().filter(|e|e.key.as_deref()==Some("victory_points")){if let Some(b)=block(Some(&e.value)){let vals:Vec<u32>=b.iter().filter_map(|x|atom(Some(&x.value))?.parse().ok()).collect();for pair in vals.chunks_exact(2){victory_points.insert(pair[0],pair[1]);}}}}
 let mut ps=Vec::new();
 for e in block(get(s,"provinces")).ok_or_else(||bad("missing provinces"))? {
 let p=atom(Some(&e.value)).ok_or_else(||bad("invalid province"))?.parse::<u32>()?;
 if !provinces.contains_key(&p)||province_state.insert(p,id).is_some(){return Err(bad("unknown or repeated province").into());}
 ps.push(p);
 }
 if states.insert(id,State{id,provinces:ps,owner}).is_some(){return Err(bad("duplicate state").into());}
 }
 progress("Loading strategic regions",0.86);
 if a.root().join("map/strategicregions").is_dir(){for (_,entries) in a.scripts("map/strategicregions")?{if let Some(b)=block(get(&entries,"strategic_region")){if let Some(id)=atom(get(b,"id")).and_then(|s|s.parse::<u32>().ok()){let ps=block(get(b,"provinces")).unwrap_or_default().iter().filter_map(|e|atom(Some(&e.value))?.parse::<u32>().ok()).collect();strategic_regions.insert(id,ps);}}}}
 progress("Loading country history and special connections",0.90);
 let adjacencies=a.adjacencies()?;
 let mut ideologies=BTreeMap::new();
 if a.root().join("history/countries").is_dir(){
 for (path,entries) in a.scripts("history/countries")?{
 let tag=path.file_name().and_then(|s|s.to_str()).unwrap_or("").split_whitespace().next().unwrap_or("");
 if tag.len()!=3{continue;}
 let mut politics=block(get(&entries,"set_politics")).and_then(|b|atom(get(b,"ruling_party")));
 let mut dated:Vec<_>=entries.iter().filter_map(|e|{let key=e.key.as_deref()?;let v:Vec<u32>=key.split('.').map(str::parse).collect::<std::result::Result<_,_>>().ok()?;if let [y,m,d]=v.as_slice(){if (*y,*m,*d)<=date{return Some(((*y,*m,*d),&e.value));}}None}).collect();
 dated.sort_by_key(|e|e.0);
 for (_,v) in dated{if let Some(p)=block(Some(v)).and_then(|b|block(get(b,"set_politics"))).and_then(|b|atom(get(b,"ruling_party"))){politics=Some(p);}}
 if let Some(p)=politics{ideologies.insert(tag.to_owned(),p.to_owned());}
 }}
 progress("Building world indexes",0.92);
 let world=Self{provinces,states,province_state,countries,country_colors,localization,localization_ru,strategic_regions,victory_points,adjacencies,ideologies,neighbors:BTreeMap::new()};
 progress("World data ready",1.0);
 Ok(world)
 }
 pub fn owner(&self,p:u32)->Option<&str>{self.states.get(self.province_state.get(&p)?)?.owner.as_deref()}
 pub fn province_name(&self,p:u32)->Option<&str>{self.localization.get(&format!("PROV_{p}")).map(String::as_str)}
 pub fn state_name(&self,s:u32)->Option<&str>{self.localization.get(&format!("STATE_{s}")).map(String::as_str)}
 pub fn country_name(&self,tag:&str)->Option<&str>{self.localization.get(tag).map(String::as_str)}
 pub fn localized_name(&self,key:&str,russian:bool)->Option<&str>{let table=if russian{&self.localization_ru}else{&self.localization};table.get(key).or_else(||self.localization.get(key)).map(String::as_str)}
}

impl World {
 pub fn color_index(&self)->std::collections::HashMap<[u8;3],u32>{
 self.provinces.values().map(|p|(p.rgb,p.id)).collect()
 }
 pub fn political_palette(&self)->std::collections::HashMap<[u8;3],[u8;3]>{
 self.provinces.values().map(|p|{
 let color=if p.kind=="sea" || p.kind=="lake" {[35,65,95]} else if let Some(tag)=self.owner(p.id){
 self.country_colors.get(tag).copied().unwrap_or([110,110,110])
 }else{[100,100,100]};
 (p.rgb,color)
 }).collect()
 }
}

/// Build an RGBA map from province RGB pixels. Borders are detected by comparing
/// neighboring province IDs; selection is highlighted without modifying source data.
pub fn compose_map(world:&World, source:&[[u8;3]], width:u32, height:u32, political:bool, selected:Option<u32>, borders:bool)->Vec<u8>{
 let ids=world.color_index();let palette=world.political_palette();let w=width as usize;let h=height as usize;
 if w.checked_mul(h)!=Some(source.len()){return Vec::new();}
 let mut out=vec![0u8;source.len()*4];
 out.par_chunks_exact_mut(4).enumerate().for_each(|(i,dst)|{
  let pixel=&source[i];
  let x=i%w;let y=i/w;let id=ids.get(pixel).copied().unwrap_or(0);
  let edge=borders && ((x+1<w && ids.get(&source[i+1]).copied().unwrap_or(0)!=id) || (y+1<h && ids.get(&source[i+w]).copied().unwrap_or(0)!=id));
  let mut c=if political {palette.get(pixel).copied().unwrap_or(*pixel)}else{*pixel};
  if selected==Some(id)&&id!=0{c=[c[0].saturating_add(65),c[1].saturating_add(65),c[2].saturating_add(65)];}
  if edge{c=[25,25,25];}
  dst.copy_from_slice(&[c[0],c[1],c[2],255]);
 });
 out
}

#[cfg(test)]
mod map_tests {
 use super::*;
 #[test]
 fn composes_rgba_and_selection() {
  let provinces=[([1,2,3],1u32),([4,5,6],2u32)];
  let mut map=BTreeMap::new();
  for (rgb,id) in provinces { map.insert(id,Province{id,rgb,kind:"land".into()}); }
  let world=World{provinces:map,states:BTreeMap::new(),province_state:BTreeMap::new(),countries:BTreeMap::new(),country_colors:BTreeMap::new(),localization:BTreeMap::new(),localization_ru:BTreeMap::new(),strategic_regions:BTreeMap::new(),victory_points:BTreeMap::new(),adjacencies:Vec::new(),ideologies:BTreeMap::new(),neighbors:BTreeMap::new()};
  let pixels=compose_map(&world,&[[1,2,3],[4,5,6]],2,1,false,Some(1),false);
  assert_eq!(pixels.len(),8);
  assert!(pixels[0]>1 && pixels[1]>2 && pixels[2]>3);
 }
}

#[derive(Debug,Clone)]
pub struct ProvinceInfo {
 pub province_id:u32,
 pub province_name:String,
 pub state_id:Option<u32>,
 pub state_name:String,
 pub owner_tag:Option<String>,
 pub owner_name:String,
 pub province_type:String,
}
impl World {
 pub fn province_info(&self,id:u32,russian:bool)->Option<ProvinceInfo>{
  let province=self.provinces.get(&id)?;
  let state_id=self.province_state.get(&id).copied();
  let state=state_id.and_then(|sid|self.states.get(&sid));
  let owner=state.and_then(|s|s.owner.as_deref());
  let name=|key:String|self.localized_name(&key,russian).unwrap_or("Unknown").to_owned();
  Some(ProvinceInfo{
   province_id:id,
   province_name:name(format!("PROV_{id}")),
   state_id,
   state_name:state_id.map(|sid|name(format!("STATE_{sid}"))).unwrap_or_else(||"Unknown".into()),
   owner_tag:owner.map(str::to_owned),
   owner_name:owner.map(|tag|self.ideologies.get(tag).and_then(|i|self.localized_name(&format!("{tag}_{i}"),russian)).or_else(||self.localized_name(tag,russian)).unwrap_or(tag).to_owned()).unwrap_or_else(||"Unowned".into()),
   province_type:province.kind.clone(),
  })
 }
}

#[cfg(test)]
#[test]
fn dated_ownership(){let e=opencw_parser::parse("owner=AAA 1939.1.1={owner=CCC} 1935.1.1={owner=BBB}").unwrap();assert_eq!(history_owner(&e,(1936,1,1)).as_deref(),Some("BBB"));}

impl World {
 pub fn province_graph(&self,source:&[[u8;3]],width:usize)->BTreeMap<u32,Vec<u32>>{
 let mut graph:BTreeMap<u32,std::collections::BTreeSet<u32>>=BTreeMap::new();
 if width==0||source.len()%width!=0{return BTreeMap::new();}
 let ids=self.color_index();
 let mut connect=|a:u32,b:u32|{if a!=b&&a!=0&&b!=0{graph.entry(a).or_default().insert(b);graph.entry(b).or_default().insert(a);}};
 for (i,p) in source.iter().enumerate(){if let Some(&a)=ids.get(p){if i%width+1<width{if let Some(&b)=ids.get(&source[i+1]){connect(a,b);}}if i+width<source.len(){if let Some(&b)=ids.get(&source[i+width]){connect(a,b);}}}}
 for e in &self.adjacencies{if e.kind!="impassable"&&self.provinces.contains_key(&e.from)&&self.provinces.contains_key(&e.to){connect(e.from,e.to);}}
 for e in &self.adjacencies{if e.kind=="impassable"{if let Some(n)=graph.get_mut(&e.from){n.remove(&e.to);}if let Some(n)=graph.get_mut(&e.to){n.remove(&e.from);}}}
 graph.into_iter().map(|(k,v)|(k,v.into_iter().collect())).collect()
 }
}
