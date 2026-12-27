mod ui;
mod loader;
use std::{collections::{HashMap,HashSet},sync::{Arc,mpsc}};
use winit::{application::ApplicationHandler,event::{WindowEvent,ElementState,MouseButton,MouseScrollDelta},event_loop::{ActiveEventLoop,EventLoop},keyboard::{KeyCode,PhysicalKey},window::{Window,WindowId}};
struct App { pixels:Vec<u8>,source:Vec<[u8;3]>,width:u32,height:u32,ids:HashMap<[u8;3],u32>,owners:HashMap<u32,String>,state_for:HashMap<u32,u32>,world:opencw_world::World,gpu:Option<Gpu>,center:[f32;2],zoom:f32,cursor:[f64;2],drag:bool,selected:Option<u32>,political:bool,borders:bool,russian:bool,assets:opencw_assets::Assets }
struct Gpu { window:Arc<Window>,surface:wgpu::Surface<'static>,device:wgpu::Device,queue:wgpu::Queue,config:wgpu::SurfaceConfiguration,pipeline:wgpu::RenderPipeline,group:wgpu::BindGroup,camera:wgpu::Buffer,texture:wgpu::Texture,width:u32,height:u32,ctx:egui::Context,input:egui_winit::State,renderer:egui_wgpu::Renderer,frame_ms:f32,flags:HashMap<String,Option<egui::TextureHandle>>,system:sysinfo::System,flag_tx:mpsc::Sender<(String,Result<Option<image::RgbaImage>,String>)>,flag_rx:mpsc::Receiver<(String,Result<Option<image::RgbaImage>,String>)>,pending_flags:HashSet<String> }
impl Gpu {
 async fn new(window:Arc<Window>,w:u32,h:u32,pixels:&[u8],source:&[[u8;3]])->Result<Self,String>{
 let instance=wgpu::Instance::default();let surface=instance.create_surface(window.clone()).map_err(|e|e.to_string())?;
 let adapter=instance.request_adapter(&wgpu::RequestAdapterOptions{compatible_surface:Some(&surface),..Default::default()}).await.ok_or("No adapter")?;
 let (device,queue)=adapter.request_device(&wgpu::DeviceDescriptor::default(),None).await.map_err(|e|e.to_string())?;
 let size=window.inner_size();let config=surface.get_default_config(&adapter,size.width.max(1),size.height.max(1)).ok_or("Unsupported surface")?;surface.configure(&device,&config);
 let texture=opencw_render::upload_map(&device,&queue,w,h,pixels)?;let view=texture.create_view(&Default::default());
 let original:Vec<u8>=source.iter().flat_map(|p|[p[0],p[1],p[2],255]).collect();
 let original_texture=opencw_render::upload_map(&device,&queue,w,h,&original)?;
 let original_view=original_texture.create_view(&Default::default());
 let sampler=device.create_sampler(&wgpu::SamplerDescriptor{mag_filter:wgpu::FilterMode::Nearest,min_filter:wgpu::FilterMode::Nearest,..Default::default()});
 let shader=device.create_shader_module(wgpu::ShaderModuleDescriptor{label:Some("Map"),source:wgpu::ShaderSource::Wgsl(include_str!("../../opencw-render/src/map.wgsl").into())});
 let camera=device.create_buffer(&wgpu::BufferDescriptor{label:Some("Camera"),size:32,usage:wgpu::BufferUsages::UNIFORM|wgpu::BufferUsages::COPY_DST,mapped_at_creation:false});
 let pipeline=device.create_render_pipeline(&wgpu::RenderPipelineDescriptor{label:Some("Map"),layout:None,vertex:wgpu::VertexState{module:&shader,entry_point:Some("vs_main"),buffers:&[],compilation_options:Default::default()},fragment:Some(wgpu::FragmentState{module:&shader,entry_point:Some("fs_main"),targets:&[Some(config.format.into())],compilation_options:Default::default()}),primitive:Default::default(),depth_stencil:None,multisample:Default::default(),multiview:None,cache:None});
 let group=device.create_bind_group(&wgpu::BindGroupDescriptor{label:None,layout:&pipeline.get_bind_group_layout(0),entries:&[wgpu::BindGroupEntry{binding:0,resource:wgpu::BindingResource::TextureView(&view)},wgpu::BindGroupEntry{binding:1,resource:wgpu::BindingResource::Sampler(&sampler)},wgpu::BindGroupEntry{binding:2,resource:camera.as_entire_binding()},wgpu::BindGroupEntry{binding:3,resource:wgpu::BindingResource::TextureView(&original_view)}]});
 let ctx=egui::Context::default();
 let input=egui_winit::State::new(ctx.clone(),egui::ViewportId::ROOT,window.as_ref(),Some(window.scale_factor() as f32),None,Some(device.limits().max_texture_dimension_2d as usize));
 let renderer=egui_wgpu::Renderer::new(&device,config.format,None,1,false);
 let (flag_tx,flag_rx)=mpsc::channel();
 Ok(Self{window,surface,device,queue,config,pipeline,group,camera,texture,width:w,height:h,ctx,input,renderer,frame_ms:0.0,flags:HashMap::new(),system:sysinfo::System::new(),flag_tx,flag_rx,pending_flags:HashSet::new()})
 }
 fn request_flag(&mut self,tag:&str,root:std::path::PathBuf){
  if self.flags.contains_key(tag)||!self.pending_flags.insert(tag.to_owned()){return;}
  if self.flags.len()+self.pending_flags.len()>64{self.flags.clear();}
  let tag=tag.to_owned();let tx=self.flag_tx.clone();
  std::thread::spawn(move||{
   let result=(||->Result<Option<image::RgbaImage>,String>{
    for ext in ["tga","dds","png"]{
     let path=root.join("gfx/flags").join(format!("{tag}.{ext}"));
     if path.is_file(){return image::ImageReader::open(&path).map_err(|e|e.to_string())?.with_guessed_format().map_err(|e|e.to_string())?.decode().map(|img|Some(img.to_rgba8())).map_err(|e|e.to_string());}
    } Ok(None)
   })();
   let _=tx.send((tag,result));
  });
 }
 fn update_pixels(&self,pixels:&[u8]){self.queue.write_texture(wgpu::TexelCopyTextureInfo{texture:&self.texture,mip_level:0,origin:wgpu::Origin3d::ZERO,aspect:wgpu::TextureAspect::All},pixels,wgpu::TexelCopyBufferLayout{offset:0,bytes_per_row:Some(self.width*4),rows_per_image:Some(self.height)},wgpu::Extent3d{width:self.width,height:self.height,depth_or_array_layers:1});}
 fn update_camera(&self,center:[f32;2],zoom:f32,map_aspect:f32,selected:Option<[u8;3]>){
 let view=self.config.width as f32/self.config.height.max(1) as f32;
 let [sx,sy]=camera_scale(view,map_aspect,zoom);
 let rgb=selected.unwrap_or([0;3]);let bytes:[f32;8]=[center[0],center[1],sx,sy,rgb[0] as f32/255.0,rgb[1] as f32/255.0,rgb[2] as f32/255.0,if selected.is_some(){1.0}else{0.0}];let raw:Vec<u8>=bytes.iter().flat_map(|v|v.to_le_bytes()).collect();self.queue.write_buffer(&self.camera,0,&raw);
 }
 fn draw(&mut self,selected:Option<&ui::ProvincePanel>,russian:bool)->Result<(),wgpu::SurfaceError>{let start=std::time::Instant::now();while let Ok((tag,result))=self.flag_rx.try_recv(){self.pending_flags.remove(&tag);let texture=match result{Ok(Some(img))=>{let size=[img.width() as usize,img.height() as usize];Some(self.ctx.load_texture(format!("flag_{tag}"),egui::ColorImage::from_rgba_unmultiplied(size,img.as_raw()),egui::TextureOptions::LINEAR))},Ok(None)=>None,Err(e)=>{eprintln!("Flag {tag}: {e}");None}};self.flags.insert(tag,texture);}let frame=self.surface.get_current_texture()?;let view=frame.texture.create_view(&Default::default());let mut enc=self.device.create_command_encoder(&Default::default());{let mut p=enc.begin_render_pass(&wgpu::RenderPassDescriptor{label:None,color_attachments:&[Some(wgpu::RenderPassColorAttachment{view:&view,resolve_target:None,ops:wgpu::Operations{load:wgpu::LoadOp::Clear(wgpu::Color::BLACK),store:wgpu::StoreOp::Store}})],depth_stencil_attachment:None,timestamp_writes:None,occlusion_query_set:None});p.set_pipeline(&self.pipeline);p.set_bind_group(0,&self.group,&[]);p.draw(0..3,0..1);}let raw=self.input.take_egui_input(&self.window);
 self.system.refresh_cpu_usage();self.system.refresh_memory();
 let stats=ui::RuntimeStats{frame_ms:self.frame_ms,cpu_usage:self.system.global_cpu_usage(),ram_used:self.system.used_memory(),ram_total:self.system.total_memory(),cpu_threads:std::thread::available_parallelism().map(|n|n.get()).unwrap_or(1),map_bytes:u64::from(self.width)*u64::from(self.height)*3,texture_bytes:u64::from(self.width)*u64::from(self.height)*8};
 let output=self.ctx.run(raw,|ctx|ui::draw_side_panel(ctx,selected,stats,russian));
 self.input.handle_platform_output(&self.window,output.platform_output);
 let jobs=self.ctx.tessellate(output.shapes,output.pixels_per_point);
 let screen=egui_wgpu::ScreenDescriptor{size_in_pixels:[self.config.width,self.config.height],pixels_per_point:output.pixels_per_point};
 for (id,delta) in &output.textures_delta.set{self.renderer.update_texture(&self.device,&self.queue,*id,delta);}
 let extra=self.renderer.update_buffers(&self.device,&self.queue,&mut enc,&jobs,&screen);
 {let pass=enc.begin_render_pass(&wgpu::RenderPassDescriptor{label:Some("UI"),color_attachments:&[Some(wgpu::RenderPassColorAttachment{view:&view,resolve_target:None,ops:wgpu::Operations{load:wgpu::LoadOp::Load,store:wgpu::StoreOp::Store}})],depth_stencil_attachment:None,timestamp_writes:None,occlusion_query_set:None});
 self.renderer.render(&mut pass.forget_lifetime(),&jobs,&screen);}
 self.queue.submit(extra.into_iter().chain(std::iter::once(enc.finish())));frame.present();
 for id in &output.textures_delta.free{self.renderer.free_texture(id);}
 self.frame_ms=start.elapsed().as_secs_f32()*1000.0;Ok(())}
}
impl App {
 fn refresh_map(&mut self){let pixels=opencw_world::compose_map(&self.world,&self.source,self.width,self.height,self.political,None,self.borders);if let Some(g)=&self.gpu{g.update_pixels(&pixels);g.window.request_redraw();}}
 fn redraw(&mut self){if let Some(g)=&self.gpu{g.update_camera(self.center,self.zoom,self.width as f32/self.height.max(1) as f32,self.selected.and_then(|id|self.world.provinces.get(&id)).map(|p|p.rgb));g.window.request_redraw();}}
 fn pick(&self,pos:[f64;2])->Option<u32>{
 let g=self.gpu.as_ref()?;let size=g.window.inner_size();
 if size.width==0||size.height==0{return None;}
 let [sx,sy]=camera_scale(size.width as f32/size.height as f32,self.width as f32/self.height as f32,self.zoom);
 let x=self.center[0]+(pos[0] as f32/size.width as f32-0.5)*sx;
 let y=self.center[1]+(pos[1] as f32/size.height as f32-0.5)*sy;
 if !(0.0..1.0).contains(&x)||!(0.0..1.0).contains(&y){return None;}
 let px=(x*self.width as f32) as usize;let py=(y*self.height as f32) as usize;
 self.ids.get(self.source.get(py*self.width as usize+px)?).copied()
 }
}
impl ApplicationHandler for App {
 fn resumed(&mut self,el:&ActiveEventLoop){if self.gpu.is_some(){return;}let result=el.create_window(Window::default_attributes().with_title("OpenCW 0.1.0").with_inner_size(winit::dpi::LogicalSize::new(1280,720))).map_err(|e|e.to_string()).and_then(|w|pollster::block_on(Gpu::new(Arc::new(w),self.width,self.height,&self.pixels,&self.source)));match result{Ok(g)=>{self.gpu=Some(g);self.pixels.clear();self.pixels.shrink_to_fit();self.redraw();},Err(e)=>{eprintln!("{e}");el.exit();}}}
 fn window_event(&mut self,el:&ActiveEventLoop,id:WindowId,event:WindowEvent){if self.gpu.as_ref().is_none_or(|g|id!=g.window.id()){return;}if let Some(g)=self.gpu.as_mut(){let response=g.input.on_window_event(&g.window,&event);if response.repaint{g.window.request_redraw();}if response.consumed && matches!(&event,WindowEvent::MouseInput{..}|WindowEvent::MouseWheel{..}|WindowEvent::CursorMoved{..}|WindowEvent::KeyboardInput{..}){self.drag=false;return;}}match event{
 WindowEvent::CloseRequested=>el.exit(),
 WindowEvent::Resized(s)=>{if s.width>0&&s.height>0{let g=self.gpu.as_mut().unwrap();g.config.width=s.width;g.config.height=s.height;g.surface.configure(&g.device,&g.config);self.redraw();}},
 WindowEvent::CursorMoved{position,..}=>{let now=[position.x,position.y];if self.drag{if let Some(g)=&self.gpu{let size=g.window.inner_size();let dx=(now[0]-self.cursor[0]) as f32/size.width.max(1) as f32;let dy=(now[1]-self.cursor[1]) as f32/size.height.max(1) as f32;let [sx,sy]=camera_scale(size.width as f32/size.height.max(1) as f32,self.width as f32/self.height as f32,self.zoom);self.center[0]=(self.center[0]-dx*sx).clamp(0.0,1.0);self.center[1]=(self.center[1]-dy*sy).clamp(0.0,1.0);}}self.cursor=now;if self.drag{self.redraw();}},
 WindowEvent::MouseInput{state,button:MouseButton::Right,..}=>{self.drag=state==ElementState::Pressed;},
 WindowEvent::MouseInput{state:ElementState::Pressed,button:MouseButton::Left,..}=>{if let Some(id)=self.pick(self.cursor){if self.selected!=Some(id){self.selected=Some(id);self.redraw();}let owner=self.state_for.get(&id).and_then(|s|self.owners.get(s)).map(String::as_str).unwrap_or("Unowned");let state=self.state_for.get(&id).copied().unwrap_or(0);let province_key=format!("PROV_{id}");let state_key=format!("STATE_{state}");let province_name=self.world.localized_name(&province_key,self.russian).unwrap_or("Unknown province");let state_name=self.world.localized_name(&state_key,self.russian).unwrap_or("Unknown state");let country_name=self.world.localized_name(owner,self.russian).unwrap_or(owner);if let Some(g)=&self.gpu{g.window.set_title(&format!("OpenCW | {province_name} ({id}) | {state_name} | {country_name}"));}}},
 WindowEvent::MouseWheel{delta,..}=>{let d=match delta{MouseScrollDelta::LineDelta(_,y)=>y,MouseScrollDelta::PixelDelta(p)=>p.y as f32/40.0};self.zoom=(self.zoom*1.15f32.powf(d)).clamp(1.0,32.0);self.redraw();},
 WindowEvent::KeyboardInput{event,..} if event.state==ElementState::Pressed=>{if let PhysicalKey::Code(code)=event.physical_key{match code{KeyCode::Home=>{self.center=[0.5,0.5];self.zoom=1.0;self.redraw();},KeyCode::F1=>{self.political=true;self.refresh_map();},KeyCode::F2=>{self.political=false;self.refresh_map();},KeyCode::F3=>{self.borders=!self.borders;self.refresh_map();},KeyCode::F4=>{self.russian=!self.russian;self.redraw();if let Some(id)=self.selected{let owner=self.state_for.get(&id).and_then(|s|self.owners.get(s)).map(String::as_str).unwrap_or("Unowned");let state=self.state_for.get(&id).copied().unwrap_or(0);let pn=self.world.localized_name(&format!("PROV_{id}"),self.russian).unwrap_or("Unknown province");let sn=self.world.localized_name(&format!("STATE_{state}"),self.russian).unwrap_or("Unknown state");let cn=self.world.localized_name(owner,self.russian).unwrap_or(owner);if let Some(g)=&self.gpu{g.window.set_title(&format!("OpenCW | {pn} ({id}) | {sn} | {cn}"));}}},_=>{}}}},
 WindowEvent::RedrawRequested=>{let mut panel=self.selected.and_then(|id|self.world.province_info(id,self.russian)).map(|p|ui::ProvincePanel{id:p.province_id,province:p.province_name,state:p.state_name,country:p.owner_name,tag:p.owner_tag.unwrap_or_default(),kind:p.province_type,flag:None});if let Some(g)=&mut self.gpu{
 if let Some(p)=panel.as_mut(){if !p.tag.is_empty(){
 if !g.flags.contains_key(&p.tag){g.request_flag(&p.tag,self.assets.root().to_path_buf());}
 p.flag=g.flags.get(&p.tag).and_then(|f|f.as_ref()).map(|f|f.id());
 }}
 if let Err(e)=g.draw(panel.as_ref(),self.russian){match e{wgpu::SurfaceError::Lost|wgpu::SurfaceError::Outdated=>{g.surface.configure(&g.device,&g.config);g.window.request_redraw();},wgpu::SurfaceError::OutOfMemory=>el.exit(),_=>eprintln!("{e}")}}}},
 _=>{}
 }}
}
fn main(){if let Err(e)=run(){eprintln!("{e}");std::process::exit(1);}}
fn run()->Result<(),Box<dyn std::error::Error+Send+Sync>>{
 let root=std::path::PathBuf::from(std::env::args_os().nth(1).ok_or("Usage: opencw-app <HOI4 directory>")?);let assets=opencw_assets::Assets::open(&root)?;let world=opencw_world::World::load(&assets)?;let map=opencw_assets::Assets::map_image_async(assets.root().to_path_buf()).join().map_err(|_|"Map loading worker panicked")??;let(width,height)=map.dimensions();let source:Vec<[u8;3]>=map.pixels().map(|p|p.0).collect();let ids=world.color_index();let owners=world.states.values().filter_map(|s|s.owner.as_ref().map(|o|(s.id,o.clone()))).collect();let state_for=world.province_state.iter().map(|(p,s)|(*p,*s)).collect();let pixels=opencw_world::compose_map(&world,&source,width,height,true,None,true);EventLoop::new()?.run_app(&mut App{pixels,source,width,height,ids,owners,state_for,world,gpu:None,center:[0.5,0.5],zoom:1.0,cursor:[0.0,0.0],drag:false,selected:None,political:true,borders:true,russian:false,assets})?;Ok(())
}

fn camera_scale(view:f32,map:f32,zoom:f32)->[f32;2]{
 if view>map{[view/map/zoom,1.0/zoom]}else{[1.0/zoom,map/view/zoom]}
}
#[cfg(test)]
mod camera_tests{
 use super::*;
 #[test] fn zoom_reduces_visible_extent(){assert_eq!(camera_scale(2.0,2.0,2.0),[0.5,0.5]);}
 #[test] fn aspect_preserved(){assert_eq!(camera_scale(2.0,1.0,1.0),[2.0,1.0]);}
}
