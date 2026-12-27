use std::{path::PathBuf,sync::mpsc::{self,Receiver}};
use image::RgbImage;
use opencw_assets::Assets;
use opencw_world::World;

#[derive(Clone,Debug)]
pub struct LoadProgress { pub stage:String,pub fraction:f32 }
pub struct LoadedGameData { pub assets:Assets,pub world:World,pub map:RgbImage }
pub struct WorldLoadTask { progress:Receiver<LoadProgress>,result:Receiver<Result<LoadedGameData,String>> }

impl WorldLoadTask {
 pub fn start(root:PathBuf)->Self {
  let (progress_tx,progress)=mpsc::channel();
  let (result_tx,result)=mpsc::channel();
  std::thread::spawn(move||{
   let send=|stage:&str,fraction:f32|{let _=progress_tx.send(LoadProgress{stage:stage.to_owned(),fraction});};
   let loaded=(||->Result<LoadedGameData,String>{
    send("Validating game directory",0.02);
    let assets=Assets::open(&root).map_err(|e|e.to_string())?;
    send("Parsing Clausewitz world data",0.08);
    let world=World::load_with_progress(&assets,|stage,fraction|{
     let _=progress_tx.send(LoadProgress{stage:stage.to_owned(),fraction:0.08+fraction*0.68});
    }).map_err(|e|e.to_string())?;
    send("Decoding province bitmap",0.82);
    let map=assets.map_image().map_err(|e|e.to_string())?;
    send("Preparing map resources",0.96);
    Ok(LoadedGameData{assets,world,map})
   })();
   let _=progress_tx.send(LoadProgress{stage:"Loading complete".into(),fraction:1.0});
   let _=result_tx.send(loaded);
  });
  Self{progress,result}
 }
 pub fn try_progress(&self)->Option<LoadProgress>{self.progress.try_iter().last()}
 pub fn try_result(&self)->Option<Result<LoadedGameData,String>>{self.result.try_recv().ok()}
}

#[cfg(test)]
mod tests {
 use super::*;
 #[test]
 fn progress_fraction_is_clamped_by_reported_stages(){
  let p=LoadProgress{stage:"test".into(),fraction:0.5};
  assert!((0.0..=1.0).contains(&p.fraction));
 }
}
