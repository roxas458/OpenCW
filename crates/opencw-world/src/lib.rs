use std::collections::BTreeMap;
use opencw_assets::{Assets,Province,Result};
use opencw_parser::{Entry,Value};
#[derive(Debug)] pub struct State {pub id:u32,pub provinces:Vec<u32>,pub owner:Option<String>}
pub struct World {pub provinces:BTreeMap<u32,Province>,pub states:BTreeMap<u32,State>,pub province_state:BTreeMap<u32,u32>,pub countries:BTreeMap<String,String>,pub country_colors:BTreeMap<String,[u8;3]>}
fn get<'a>(e:&'a [Entry],k:&str)->Option<&'a Value>{e.iter().find(|x|x.key.as_deref()==Some(k)).map(|x|&x.value)}
fn block(v:Option<&Value>)->Option<&[Entry]>{match v {Some(Value::Block(b))=>Some(b),_=>None}}
fn atom(v:Option<&Value>)->Option<&str>{match v{Some(Value::Atom(a))=>Some(a),_=>None}}
fn bad(s:&str)->std::io::Error{std::io::Error::new(std::io::ErrorKind::InvalidData,s)}
impl World {
 pub fn load(a:&Assets)->Result<Self>{
 let provinces:BTreeMap<_,_>=a.provinces()?.into_iter().map(|p|(p.id,p)).collect();
 let mut states=BTreeMap::new();let mut province_state=BTreeMap::new();let mut countries=BTreeMap::new();let mut country_colors=BTreeMap::new();
 for (_,entries) in a.scripts("common/country_tags")? {for e in entries {if let (Some(k),Value::Atom(v))=(e.key,e.value){countries.insert(k,v);}}}
 for (_,entries) in a.scripts("common/countries")? {\n for e in &entries { if let (Some(tag),Value::Block(body))=(&e.key,&e.value) {\n if let Some(Value::Block(rgb))=get(body,"color") { let vals:Vec<u8>=rgb.iter().filter_map(|x|atom(Some(&x.value)).and_then(|v|v.parse().ok())).collect(); if vals.len()>=3 {country_colors.insert(tag.clone(),[vals[0],vals[1],vals[2]]);} }\n }}\n }\n for (_,entries) in a.scripts("history/states")? {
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
 Ok(Self{provinces,states,province_state,countries,country_colors})
 }
 pub fn owner(&self,p:u32)->Option<&str>{self.states.get(self.province_state.get(&p)?)?.owner.as_deref()}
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
 }e std::collections::BTreeMap;
use opencw_assets::{Assets,Province,Result};
use opencw_parser::{Entry,Value};
#[derive(Debug)] pub struct State {pub id:u32,pub provinces:Vec<u32>,pub owner:Option<String>}
pub struct World {pub provinces:BTreeMap<u32,Province>,pub states:BTreeMap<u32,State>,pub province_state:BTreeMap<u32,u32>,pub countries:BTreeMap<String,String>,pub country_colors:BTreeMap<String,[u8;3]>}
fn get<'a>(e:&'a [Entry],k:&str)->Option<&'a Value>{e.iter().find(|x|x.key.as_deref()==Some(k)).map(|x|&x.value)}
fn block(v:Option<&Value>)->Option<&[Entry]>{match v {Some(Value::Block(b))=>Some(b),_=>None}}
fn atom(v:Option<&Value>)->Option<&str>{match v{Some(Value::Atom(a))=>Some(a),_=>None}}
fn bad(s:&str)->std::io::Error{std::io::Error::new(std::io::ErrorKind::InvalidData,s)}
impl World {
 pub fn load(a:&Assets)->Result<Self>{
 let provinces:BTreeMap<_,_>=a.provinces()?.into_iter().map(|p|(p.id,p)).collect();
 let mut states=BTreeMap::new();let mut province_state=BTreeMap::new();let mut countries=BTreeMap::new();let mut country_colors=BTreeMap::new();
 for (_,entries) in a.scripts("common/country_tags")? {for e in entries {if let (Some(k),Value::Atom(v))=(e.key,e.value){countries.insert(k,v);}}}
 for (_,entries) in a.scripts("common/countries")? {\n for e in &entries { if let (Some(tag),Value::Block(body))=(&e.key,&e.value) {\n if let Some(Value::Block(rgb))=get(body,"color") { let vals:Vec<u8>=rgb.iter().filter_map(|x|atom(Some(&x.value)).and_then(|v|v.parse().ok())).collect(); if vals.len()>=3 {country_colors.insert(tag.clone(),[vals[0],vals[1],vals[2]]);} }\n }}\n }\n for (_,entries) in a.scripts("history/states")? {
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
 Ok(Self{provinces,states,province_state,countries,country_colors})
 }
 pub fn owner(&self,p:u32)->Option<&str>{self.states.get(self.province_state.get(&p)?)?.owner.as_deref()}
}

impl World {
 pub fn color_index(&self)->std::collections::HashMap<[u8;3],u32>{
 self.provinces.values().map(|p|(p.rgb,p.id)).collect()
 }
 pub fn political_palette(&self)->std::collections::HashMap<[u8;3],[u8;3]>{
 self.provinces.values().map(|p|{
 let color=if p.kind=="sea" || p.kind=="lake" {[35,65,95]} else if let Some(tag)=self.owner(p.id){
 let hash=tag.bytes().fold(2166136261u32,|h,b|(h^u32::from(b)).wrapping_mul(16777619));
 [70+(hash&127) as u8,70+((hash>>8)&127) as u8,70+((hash>>16)&127) as u8]
 }else{[100,100,100]};
 (p.rgb,color)
 }).collect()
 }
}
