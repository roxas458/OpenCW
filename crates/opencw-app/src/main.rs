use std::sync::Arc;
use winit::{application::ApplicationHandler,event::WindowEvent,event_loop::{ActiveEventLoop,EventLoop},window::{Window,WindowId}};
struct App { pixels:Vec<u8>, width:u32,height:u32, gpu:Option<Gpu> }
struct Gpu { window:Arc<Window>, surface:wgpu::Surface<'static>,device:wgpu::Device,queue:wgpu::Queue,config:wgpu::SurfaceConfiguration,pipeline:wgpu::RenderPipeline,group:wgpu::BindGroup }
impl Gpu {
 async fn new(window:Arc<Window>,w:u32,h:u32,pixels:&[u8])->Result<Self,String>{
 let instance=wgpu::Instance::default();
 let surface=instance.create_surface(window.clone()).map_err(|e|e.to_string())?;
 let adapter=instance.request_adapter(&wgpu::RequestAdapterOptions{compatible_surface:Some(&surface),..Default::default()}).await.ok_or("No adapter")?;
 let (device,queue)=adapter.request_device(&wgpu::DeviceDescriptor::default(),None).await.map_err(|e|e.to_string())?;
 let size=window.inner_size();
 let config=surface.get_default_config(&adapter,size.width.max(1),size.height.max(1)).ok_or("Unsupported surface")?;
 surface.configure(&device,&config);
 let texture=opencw_render::upload_map(&device,&queue,w,h,pixels)?;
 let view=texture.create_view(&Default::default());
 let sampler=device.create_sampler(&wgpu::SamplerDescriptor{mag_filter:wgpu::FilterMode::Nearest,min_filter:wgpu::FilterMode::Nearest,..Default::default()});
 let shader=device.create_shader_module(wgpu::ShaderModuleDescriptor{label:Some("Map"),source:wgpu::ShaderSource::Wgsl(include_str!("../../opencw-render/src/map.wgsl").into())});
 let pipeline=device.create_render_pipeline(&wgpu::RenderPipelineDescriptor{label:Some("Map"),layout:None,vertex:wgpu::VertexState{module:&shader,entry_point:Some("vs_main"),buffers:&[],compilation_options:Default::default()},fragment:Some(wgpu::FragmentState{module:&shader,entry_point:Some("fs_main"),targets:&[Some(config.format.into())],compilation_options:Default::default()}),primitive:Default::default(),depth_stencil:None,multisample:Default::default(),multiview:None,cache:None});
 let uniform=device.create_buffer(&wgpu::BufferDescriptor{label:Some("Camera"),size:16,usage:wgpu::BufferUsages::UNIFORM|wgpu::BufferUsages::COPY_DST,mapped_at_creation:false});
 let bytes:Vec<u8>=[0.5f32,0.5,1.0,1.0].iter().flat_map(|x|x.to_le_bytes()).collect();
 queue.write_buffer(&uniform,0,&bytes);
 let group=device.create_bind_group(&wgpu::BindGroupDescriptor{label:None,layout:&pipeline.get_bind_group_layout(0),entries:&[wgpu::BindGroupEntry{binding:0,resource:wgpu::BindingResource::TextureView(&view)},wgpu::BindGroupEntry{binding:1,resource:wgpu::BindingResource::Sampler(&sampler)},wgpu::BindGroupEntry{binding:2,resource:uniform.as_entire_binding()}]});
 Ok(Self{window,surface,device,queue,config,pipeline,group})
 }
 fn draw(&self)->Result<(),wgpu::SurfaceError>{
 let frame=self.surface.get_current_texture()?;
 let view=frame.texture.create_view(&Default::default());
 let mut encoder=self.device.create_command_encoder(&Default::default());
 {let mut pass=encoder.begin_render_pass(&wgpu::RenderPassDescriptor{label:None,color_attachments:&[Some(wgpu::RenderPassColorAttachment{view:&view,resolve_target:None,ops:wgpu::Operations{load:wgpu::LoadOp::Clear(wgpu::Color::BLACK),store:wgpu::StoreOp::Store}})],depth_stencil_attachment:None,timestamp_writes:None,occlusion_query_set:None});
 pass.set_pipeline(&self.pipeline);pass.set_bind_group(0,&self.group,&[]);pass.draw(0..3,0..1);}
 self.queue.submit(Some(encoder.finish()));frame.present();Ok(())
 }
}
impl ApplicationHandler for App {
 fn resumed(&mut self,el:&ActiveEventLoop){
 if self.gpu.is_some(){return;}
 let result=el.create_window(Window::default_attributes().with_title("OpenCW 0.1.0").with_inner_size(winit::dpi::LogicalSize::new(1280,720))).map_err(|e|e.to_string()).and_then(|w|pollster::block_on(Gpu::new(Arc::new(w),self.width,self.height,&self.pixels)));
 match result{Ok(g)=>{g.window.request_redraw();self.gpu=Some(g);},Err(e)=>{eprintln!("{e}");el.exit();}}
 }
 fn window_event(&mut self,el:&ActiveEventLoop,id:WindowId,event:WindowEvent){
 let Some(g)=self.gpu.as_mut() else{return;};if id!=g.window.id(){return;}
 match event{
 WindowEvent::CloseRequested=>el.exit(),
 WindowEvent::Resized(s) if s.width>0 && s.height>0=>{g.config.width=s.width;g.config.height=s.height;g.surface.configure(&g.device,&g.config);g.window.request_redraw();},
 WindowEvent::RedrawRequested=>{if let Err(e)=g.draw(){match e{wgpu::SurfaceError::Lost|wgpu::SurfaceError::Outdated=>{g.surface.configure(&g.device,&g.config);g.window.request_redraw();},wgpu::SurfaceError::OutOfMemory=>el.exit(),_=>eprintln!("{e}")}}},
 _=>{}
 }
 }
}
fn main(){if let Err(e)=run(){eprintln!("{e}");std::process::exit(1);}}
fn run()->Result<(),Box<dyn std::error::Error+Send+Sync>>{
 let root=std::env::args_os().nth(1).ok_or("Usage: opencw-app <HOI4 directory>")?;
 let assets=opencw_assets::Assets::open(root)?;
 let world=opencw_world::World::load(&assets)?;
 let map=assets.map_image()?;
 let (width,height)=map.dimensions();
 let palette=world.political_palette();
 let pixels=map.pixels().flat_map(|p|{let c=palette.get(&p.0).copied().unwrap_or(p.0);[c[0],c[1],c[2],255]}).collect();
 EventLoop::new()?.run_app(&mut App{pixels,width,height,gpu:None})?;
 Ok(())
}
