use std::collections::BTreeMap;
use rayon::prelude::*;
use opencw_assets::{Assets,Province,Result};
use opencw_parser::{Entry,Value};
#[derive(Debug)] pub struct State {pub id:u32,pub provinces:Vec<u32>,pub owner:Option<String>}
pub struct World {pub provinces:BTreeMap<u32,Province>,pub states:BTreeMap<u32,State>,pub province_state:BTreeMap<u32,u32>,pub countries:BTreeMap<String,String>,pub country_colors:BTreeMap<String,[u8;3]>,pub localization:BTreeMap<String,String>,pub localization_ru:BTreeMap<String,String>}
fn get<'a>(e:&'a [Entry],k:&str)->Option<&'a Value>{e.iter().find(|x|x.key.as_deref()==Some(k)).map(|x|&x.value)}
fn block(v:Option<&Value>)->Option<&[Entry]>{match v {Some(Value::Block(b))=>Some(b),_=>None}}
fn atom(v:Option<&Value>)->Option<&str>{match v{Some(Value::Atom(a))=>Some(a),_=>None}}
fn bad(s:&str)->std::io::Error{std::io::Error::new(std::io::ErrorKind::InvalidData,s)}
impl World {
 pub fn load(a:&Assets)->Result<Self>{
 let provinces:BTreeMap<_,_>=a.provinces()?.into_iter().map(|p|(p.id,p)).collect();
 let mut states=BTreeMap::new();let mut province_state=BTreeMap::new();let mut countries=BTreeMap::new();let mut country_colors=BTreeMap::new();let localization=a.localization("english")?;let localization_ru=a.localization("russian").unwrap_or_default();
 for (_,entries) in a.scripts("common/country_tags")? {for e in entries {if let (Some(k),Value::Atom(v))=(e.key,e.value){countries.insert(k,v);}}}
 for (path,entries) in a.scripts("common/countries")? {
 let file=path.file_name().and_then(|x|x.to_str()).unwrap_or("");
 let tag=countries.iter().find(|(_,mapped)| mapped.ends_with(file)).map(|(tag,_)|tag.clone());
 if let (Some(tag),Some(Value::Block(rgb)))=(tag,get(&entries,"color")) {
 let vals:Vec<u8>=rgb.iter().filter_map(|x|atom(Some(&x.value)).and_then(|v|v.parse().ok())).collect();
 if vals.len()>=3 {country_colors.insert(tag,[vals[0],vals[1],vals[2]]);}
 }
 }
 for (_,entries) in a.scripts("history/states")? {
 let s=block(get(&entries,"state")).ok_or_else(||bad("missing state block"))?;
 let id=atom(get(s,"id")).ok_or_else(||bad("missing state id"))?.parse::<u32>()?;
 let owner=block(get(s,"history")).and_then(|h|atom(get(h,"owner"))).map(str::to_owned);
 let mut ps=Vec::new();
 for e in block(get(s,"provinces")).ok_or_else(||bad("missing provinces"))? {
 let p=atom(Some(&e.value)).ok_or_else(||bad("invalid province"))?.parse::<u32>()?;
 if !provinces.contains_key(&p)||province_state.insert(p,id).is_some(){return Err(bad("unknown or repeated province").into());}
 ps.push(p);
 }
 if states.insert(id,State{id,provinces:ps,owner}).is_some(){return Err(bad("duplicate state").into());}
 }
 Ok(Self{provinces,states,province_state,countries,country_colors,localization,localization_ru})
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
 let rows:Vec<[u8;4]>=source.par_iter().enumerate().map(|(i,pixel)|{
  let x=i%w;let y=i/w;let id=ids.get(pixel).copied().unwrap_or(0);
  let edge=borders && ((x+1<w && ids.get(&source[i+1]).copied().unwrap_or(0)!=id) || (y+1<h && ids.get(&source[i+w]).copied().unwrap_or(0)!=id));
  let mut c=if political {palette.get(pixel).copied().unwrap_or(*pixel)}else{*pixel};
  if selected==Some(id)&&id!=0{c=[c[0].saturating_add(65),c[1].saturating_add(65),c[2].saturating_add(65)];}
  if edge{c=[25,25,25];}
  [c[0],c[1],c[2],255]
 }).collect();
 rows.into_iter().flatten().collect()
}se std::collections::BTreeMap;
use rayon::prelude::*;
use opencw_assets::{Assets,Province,Result};
use opencw_parser::{Entry,Value};
#[derive(Debug)] pub struct State {pub id:u32,pub provinces:Vec<u32>,pub owner:Option<String>}
pub struct World {pub provinces:BTreeMap<u32,Province>,pub states:BTreeMap<u32,State>,pub province_state:BTreeMap<u32,u32>,pub countries:BTreeMap<String,String>,pub country_colors:BTreeMap<String,[u8;3]>,pub localization:BTreeMap<String,String>,pub localization_ru:BTreeMap<String,String>}
fn get<'a>(e:&'a [Entry],k:&str)->Option<&'a Value>{e.iter().find(|x|x.key.as_deref()==Some(k)).map(|x|&x.value)}
fn block(v:Option<&Value>)->Option<&[Entry]>{match v {Some(Value::Block(b))=>Some(b),_=>None}}
fn atom(v:Option<&Value>)->Option<&str>{match v{Some(Value::Atom(a))=>Some(a),_=>None}}
fn bad(s:&str)->std::io::Error{std::io::Error::new(std::io::ErrorKind::InvalidData,s)}
impl World {
 pub fn load(a:&Assets)->Result<Self>{
 let provinces:BTreeMap<_,_>=a.provinces()?.into_iter().map(|p|(p.id,p)).collect();
 let mut states=BTreeMap::new();let mut province_state=BTreeMap::new();let mut countries=BTreeMap::new();let mut country_colors=BTreeMap::new();let localization=a.localization("english")?;let localization_ru=a.localization("russian").unwrap_or_default();
 for (_,entries) in a.scripts("common/country_tags")? {for e in entries {if let (Some(k),Value::Atom(v))=(e.key,e.value){countries.insert(k,v);}}}
 for (path,entries) in a.scripts("common/countries")? {
 let file=path.file_name().and_then(|x|x.to_str()).unwrap_or("");
 let tag=countries.iter().find(|(_,mapped)| mapped.ends_with(file)).map(|(tag,_)|tag.clone());
 if let (Some(tag),Some(Value::Block(rgb)))=(tag,get(&entries,"color")) {
 let vals:Vec<u8>=rgb.iter().filter_map(|x|atom(Some(&x.value)).and_then(|v|v.parse().ok())).collect();
 if vals.len()>=3 {country_colors.insert(tag,[vals[0],vals[1],vals[2]]);}
 }
 }
 for (_,entries) in a.scripts("history/states")? {
 let s=block(get(&entries,"state")).ok_or_else(||bad("missing state block"))?;
 let id=atom(get(s,"id")).ok_or_else(||bad("missing state id"))?.parse::<u32>()?;
 let owner=block(get(s,"history")).and_then(|h|atom(get(h,"owner"))).map(str::to_owned);
 let mut ps=Vec::new();
 for e in block(get(s,"provinces")).ok_or_else(||bad("missing provinces"))? {
 let p=atom(Some(&e.value)).ok_or_else(||bad("invalid province"))?.parse::<u32>()?;
 if !provinces.contains_key(&p)||province_state.insert(p,id).is_some(){return Err(bad("unknown or repeated province").into());}
 ps.push(p);
 }
 if states.insert(id,State{id,provinces:ps,owner}).is_some(){return Err(bad("duplicate state").into());}
 }
 Ok(Self{provinces,states,province_state,countries,country_colors,localization,localization_ru})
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
 let mut out=Vec::with_capacity(source.len()*4);
 for y in 0..h { for x in 0..w {
  let i=y*w+x;let id=ids.get(&source[i]).copied().unwrap_or(0);
  let edge=borders && ((x+1<w && ids.get(&source[i+1]).copied().unwrap_or(0)!=id) || (y+1<h && ids.get(&source[i+w]).copied().unwrap_or(0)!=id));
  let mut c=if political {palette.get(&source[i]).copied().unwrap_or(source[i])} else {source[i]};
  if selected==Some(id) && id!=0 {c=[c[0].saturating_add(65).min(255),c[1].saturating_add(65).min(255),c[2].saturating_add(65).min(255)];}
  if edge {c=[25,25,25];}
  out.extend_from_slice(&[c[0],c[1],c[2],255]);
 }}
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
  let world=World{provinces:map,states:BTreeMap::new(),province_state:BTreeMap::new(),countries:BTreeMap::new(),country_colors:BTreeMap::new(),localization:BTreeMap::new(),localization_ru:BTreeMap::new()};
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
   owner_name:owner.map(|tag|name(tag.to_owned())).unwrap_or_else(||"Unowned".into()),
   province_type:province.kind.clone(),
  })
 }
}
