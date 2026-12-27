fn main(){
 if let Err(e)=run(){eprintln!("{e}");std::process::exit(1);}
}
fn run()->Result<(),Box<dyn std::error::Error+Send+Sync>>{
 let root=std::env::args_os().nth(1).ok_or("Usage: opencw-app <HOI4 directory>")?;
 let assets=opencw_assets::Assets::open(root)?;
 let world=opencw_world::World::load(&assets)?;
 let map=assets.map_image()?;
 let (w,h)=map.dimensions();
 let rgba:Vec<u8>=map.pixels().flat_map(|p|[p[0],p[1],p[2],255]).collect();
 let (device,queue)=pollster::block_on(opencw_render::init_gpu())?;
 let _texture=opencw_render::upload_map(&device,&queue,w,h,&rgba)?;
 println!("Loaded {} provinces, {} states, {} countries; GPU map {}x{}",world.provinces.len(),world.states.len(),world.countries.len(),w,h);
 Ok(())
}
