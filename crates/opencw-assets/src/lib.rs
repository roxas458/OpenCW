use std::{path::{Path,PathBuf},fs,io};
use rayon::prelude::*;
use opencw_parser::Entry;
pub type Result<T> = std::result::Result<T, Box<dyn std::error::Error + Send + Sync>>;
pub struct Assets { root: PathBuf, map_config:Vec<Entry> }
#[derive(Debug)]
pub struct Province { pub id:u32, pub rgb:[u8;3], pub kind:String }
fn invalid(s: impl Into<String>) -> io::Error { io::Error::new(io::ErrorKind::InvalidData,s.into()) }
impl Assets {
 pub fn open(root: impl AsRef<Path>) -> Result<Self> {
  let root= root.as_ref().canonicalize()?;
  if !root.join("map/default.map").is_file() { return Err(invalid("HOI4 map/default.map not found").into()); }
  let mut assets=Self{root,map_config:Vec::new()};assets.map_config=assets.default_map()?;Ok(assets)
 }
 pub fn script(&self, path:&Path) -> Result<Vec<Entry>> {
  let bytes=fs::read(path)?;
  let _tokens=opencw_parser::jomini_token_count(&bytes).map_err(|e| invalid(format!("{}: Jomini: {}",path.display(),e)))?;
  let text=String::from_utf8_lossy(&bytes);
  opencw_parser::parse(&text).map_err(|e| invalid(format!("{}:{}: {}",path.display(),e.offset,e.message)).into())
 }
 pub fn default_map(&self)->Result<Vec<Entry>> { self.script(&self.root.join("map/default.map")) }
 pub fn scripts(&self, dir:&str)->Result<Vec<(PathBuf,Vec<Entry>)>> {
  let mut paths=Vec::new();
  for e in fs::read_dir(self.root.join(dir))? { let p=e?.path(); if p.extension().and_then(|x|x.to_str())==Some("txt") { paths.push(p); } }
  paths.sort();
  paths.par_iter().map(|p| Ok((p.clone(),self.script(p)?))).collect()
 }
 pub fn map_path(&self,key:&str,fallback:&str)->Result<PathBuf>{
  let entries=&self.map_config;
  let name=entries.iter().find(|e|e.key.as_deref()==Some(key)).and_then(|e|match &e.value{opencw_parser::Value::Atom(s)=>Some(s.as_str()),_=>None}).unwrap_or(fallback);
  let relative=Path::new(name);
  if relative.components().any(|c|!matches!(c,std::path::Component::Normal(_))){return Err(invalid("Invalid map resource path").into());}
  Ok(self.root.join("map").join(relative))
 }
 pub fn provinces(&self)->Result<Vec<Province>> {
  let text=fs::read(self.map_path("definitions","definition.csv")?)?;
  parse_definitions(&String::from_utf8_lossy(&text))
 }
 pub fn localization(&self, language:&str)->Result<std::collections::BTreeMap<String,String>>{
  let root=self.root.join("localisation");
  let mut stack=vec![root];let mut files=Vec::new();
  while let Some(dir)=stack.pop(){if !dir.exists(){continue;}for entry in fs::read_dir(dir)?{let path=entry?.path();if path.is_dir(){stack.push(path);}else if path.extension().and_then(|x|x.to_str()).is_some_and(|x|x.eq_ignore_ascii_case("yml")){let name=path.file_name().and_then(|x|x.to_str()).unwrap_or("").to_ascii_lowercase();if name.contains(&language.to_ascii_lowercase()){files.push(path);}}}}
  files.sort();let mut result=std::collections::BTreeMap::new();
  for path in files{let bytes=fs::read(path)?;let text=String::from_utf8_lossy(&bytes);result.extend(parse_localization(&text));}
  Ok(result)
 }

 pub fn flag_image(&self,tag:&str)->Result<Option<image::RgbaImage>>{
  if tag.is_empty() || !tag.bytes().all(|b|b.is_ascii_alphanumeric() || b==b'_'){return Ok(None);}
  for ext in ["tga","dds","png"] {let path=self.root.join("gfx/flags").join(format!("{tag}.{ext}"));if path.is_file(){return Ok(Some(image::ImageReader::open(path)?.decode()?.to_rgba8()));}}
  Ok(None)
 }
 pub fn map_image_async(root:PathBuf)->std::thread::JoinHandle<Result<image::RgbImage>>{
  std::thread::spawn(move||{let path=root.join("map/provinces.bmp");Ok(image::ImageReader::open(path)?.with_guessed_format()?.decode()?.to_rgb8())})
 }
 pub fn root(&self)->&Path{&self.root}
 pub fn map_image(&self)->Result<image::RgbImage> {
  Ok(image::ImageReader::open(self.map_path("provinces","provinces.bmp")?)?.with_guessed_format()?.decode()?.to_rgb8())
 }
}
pub fn parse_definitions(text:&str)->Result<Vec<Province>> {
 let mut out=Vec::new(); let mut ids=std::collections::HashSet::new(); let mut colors=std::collections::HashSet::new();
 for (i,line) in text.lines().enumerate() {
  let line=line.trim().trim_start_matches('\u{feff}');
  if line.is_empty() || line.starts_with('#') {continue;}
  let p:Vec<_>=line.split(';').map(str::trim).collect();
  if p.len()<5 {return Err(invalid(format!("definition line {}",i+1)).into());}
  let id=p[0].parse::<u32>()?;
  let rgb=[p[1].parse::<u8>()?,p[2].parse::<u8>()?,p[3].parse::<u8>()?];
  if !ids.insert(id)||!colors.insert(rgb) {return Err(invalid("duplicate province id or color").into());}
  out.push(Province{id,rgb,kind:p[4].into()});
 }
 Ok(out)
}
#[cfg(test)] mod tests { use super::*; #[test] fn definitions(){assert_eq!(parse_definitions("1;10;20;30;land").unwrap()[0].rgb,[10,20,30]);assert!(parse_definitions("1;999;0;0;land").is_err());} }

/// Parse Paradox localization YAML rows (key:version "text") into a key/value table.
pub fn parse_localization(input:&str)->std::collections::BTreeMap<String,String>{
 let mut out=std::collections::BTreeMap::new();
 for raw in input.lines(){
  let line=raw.trim_start_matches('\u{feff}').trim();
  if line.is_empty() || line.starts_with('#') || line.starts_with("l_"){continue;}
  let Some((key,rest))=line.split_once(':') else{continue};
  let value=rest.trim().trim_start_matches(|c:char|c.is_ascii_digit()).trim_start_matches(':').trim();
  if let Some(value)=value.strip_prefix('"'){
   let mut decoded=String::new();let mut chars=value.chars();let mut escaped=false;
   for ch in chars.by_ref(){if escaped{decoded.push(match ch{'n'=>'\n','t'=>'\t',other=>other});escaped=false;}else if ch=='\\'{escaped=true;}else if ch=='"'{break;}else{decoded.push(ch);}}
   out.insert(key.trim().to_owned(),decoded);
  }
 }
 out
}

#[cfg(test)]
mod localization_tests {
 use super::*;
 #[test]
 fn parses_hoi_localization_rows() {
  let data="l_english:\n TEST_KEY:0 \"Hello World\"\n OTHER:1 \"Escaped \\\"quote\\\"\"";
  let parsed=parse_localization(data);
  assert_eq!(parsed.get("TEST_KEY").map(String::as_str),Some("Hello World"));
  assert_eq!(parsed.get("OTHER").map(String::as_str),Some("Escaped \"quote\""));
 }
}

#[derive(Debug,Clone)]
pub struct Adjacency {pub from:u32,pub to:u32,pub kind:String,pub through:Option<u32>}
impl Assets {
 pub fn adjacencies(&self)->Result<Vec<Adjacency>>{
  let path=self.map_path("adjacencies","adjacencies.csv")?;
  if !path.exists(){return Ok(Vec::new());}
  parse_adjacencies(&fs::read_to_string(path)?)
 }
}
pub fn parse_adjacencies(text:&str)->Result<Vec<Adjacency>>{
 let mut out=Vec::new();
 for (i,line) in text.lines().enumerate(){
  let line=line.trim().trim_start_matches('\u{feff}');
  if line.is_empty()||line.starts_with('#'){continue;}
  let p:Vec<_>=line.split(';').map(str::trim).collect();
  if p.first().is_some_and(|s|s.eq_ignore_ascii_case("from")){continue;}
  if p.first()==Some(&"-1"){break;}
  if p.len()<4{return Err(invalid(format!("Invalid adjacency row {}",i+1)).into());}
  out.push(Adjacency{from:p[0].parse()?,to:p[1].parse()?,kind:p[2].to_owned(),through:p[3].parse().ok()});
 }
 Ok(out)
}
#[test]
fn adjacency_rows(){let a=parse_adjacencies("From;To;Type;Through\n1;2;sea;3\n-1;-1;;-1").unwrap();assert_eq!(a[0].through,Some(3));}

#[derive(Debug,Clone)]
pub struct ProvinceTerrain {pub coastal:bool,pub terrain:String,pub continent:Option<u32>}
impl Assets {
 pub fn province_terrain(&self)->Result<std::collections::BTreeMap<u32,ProvinceTerrain>>{
 let data=fs::read(self.map_path("definitions","definition.csv")?)?;
 let mut out=std::collections::BTreeMap::new();
 for line in String::from_utf8_lossy(&data).lines(){
 let p:Vec<_>=line.trim_start_matches('\u{feff}').split(';').map(str::trim).collect();
 if p.len()<7{continue;}
 if let Ok(id)=p[0].parse::<u32>(){out.insert(id,ProvinceTerrain{coastal:p[5].eq_ignore_ascii_case("true"),terrain:p[6].to_owned(),continent:p.get(7).and_then(|v|v.parse().ok())});}
 }
 Ok(out)
 }
}
