use std::{path::{Path,PathBuf},fs,io};
use rayon::prelude::*;
use opencw_parser::Entry;
pub type Result<T> = std::result::Result<T, Box<dyn std::error::Error + Send + Sync>>;
pub struct Assets { root: PathBuf }
#[derive(Debug)]
pub struct Province { pub id:u32, pub rgb:[u8;3], pub kind:String }
fn invalid(s: impl Into<String>) -> io::Error { io::Error::new(io::ErrorKind::InvalidData,s.into()) }
impl Assets {
 pub fn open(root: impl AsRef<Path>) -> Result<Self> {
  let root= root.as_ref().canonicalize()?;
  if !root.join("map/default.map").is_file() { return Err(invalid("HOI4 map/default.map not found").into()); }
  Ok(Self{root})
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
 pub fn provinces(&self)->Result<Vec<Province>> {
  let text=fs::read(self.root.join("map/definition.csv"))?;
  parse_definitions(&String::from_utf8_lossy(&text))
 }
 pub fn map_image(&self)->Result<image::RgbImage> {
  Ok(image::ImageReader::open(self.root.join("map/provinces.bmp"))?.with_guessed_format()?.decode()?.to_rgb8())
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
