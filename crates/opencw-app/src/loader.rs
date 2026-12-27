use std::{path::PathBuf,sync::{Arc,atomic::{AtomicBool,Ordering},mpsc::{self,Receiver,TryRecvError}},time::Instant};
use opencw_assets::Assets;
use opencw_world::World;

pub struct LoadProgress { pub stage:String,pub fraction:f32 }
pub struct LoadedGameData { pub assets:Assets,pub world:World,pub source:Vec<[u8;3]>,pub pixels:Vec<u8>,pub width:u32,pub height:u32 }
pub struct WorldLoadTask { progress:Receiver<LoadProgress>,result:Receiver<Result<LoadedGameData,String>>,cancel:Arc<AtomicBool> }
impl WorldLoadTask {
 pub fn start(root:PathBuf,date:(u32,u32,u32))->Self {
  let (progress_tx,progress)=mpsc::channel();let (result_tx,result)=mpsc::channel();
  let cancel=Arc::new(AtomicBool::new(false));let stop=cancel.clone();
  std::thread::spawn(move||{
   let start=Instant::now();
   let send=|stage:&str,fraction:f32|{let _=progress_tx.send(LoadProgress{stage:stage.to_owned(),fraction});};
   let check=||if stop.load(Ordering::Relaxed){Err("Loading cancelled".to_owned())}else{Ok(())};
   let loaded=(||->Result<LoadedGameData,String>{
    check()?;send("Validating game directory",0.02);
    let assets=Assets::open(root).map_err(|e|e.to_string())?;
    let t=Instant::now();let mut world=World::load_at(&assets,date,|stage,fraction|send(stage,0.05+fraction*0.65)).map_err(|e|e.to_string())?;
    eprintln!("World data: {:?}",t.elapsed());check()?;
    send("Decoding province bitmap",0.72);let t=Instant::now();
    let map=assets.map_image().map_err(|e|e.to_string())?;let(width,height)=map.dimensions();
    let source=map.into_raw().chunks_exact(3).map(|p|[p[0],p[1],p[2]]).collect::<Vec<_>>();
    eprintln!("Bitmap: {:?}",t.elapsed());check()?;
    send("Building province connectivity",0.80);
    world.neighbors=world.province_graph(&source,width as usize);check()?;
    send("Composing political map",0.85);let t=Instant::now();
    let pixels=opencw_world::compose_map(&world,&source,width,height,true,None,true);
    eprintln!("Map composition: {:?}",t.elapsed());check()?;
    send("Uploading graphics resources",0.98);
    eprintln!("CPU loading total: {:?}",start.elapsed());
    Ok(LoadedGameData{assets,world,source,pixels,width,height})
   })();
   let _=result_tx.send(loaded);
  });
  Self{progress,result,cancel}
 }
 pub fn try_progress(&self)->Option<LoadProgress>{self.progress.try_iter().last()}
 pub fn try_result(&self)->Option<Result<LoadedGameData,String>>{match self.result.try_recv(){Ok(r)=>Some(r),Err(TryRecvError::Empty)=>None,Err(TryRecvError::Disconnected)=>Some(Err("Loading worker stopped unexpectedly".into()))}}
}
impl Drop for WorldLoadTask {fn drop(&mut self){self.cancel.store(true,Ordering::Relaxed);}}
