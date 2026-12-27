pub async fn init_gpu() -> Result<(wgpu::Device,wgpu::Queue),String> {
 let instance=wgpu::Instance::default();
 let adapter=instance.request_adapter(&wgpu::RequestAdapterOptions::default()).await.ok_or("No GPU adapter")?;
 adapter.request_device(&wgpu::DeviceDescriptor::default(),None).await.map_err(|e|e.to_string())
}
pub fn upload_map(device:&wgpu::Device,queue:&wgpu::Queue,width:u32,height:u32,rgba:&[u8])->Result<wgpu::Texture,String>{
 if width==0 || height==0 || (width as u64)*(height as u64)*4 != rgba.len() as u64 || width>device.limits().max_texture_dimension_2d || height>device.limits().max_texture_dimension_2d {return Err("Invalid map dimensions or buffer length".into());}
 let size=wgpu::Extent3d{width,height,depth_or_array_layers:1};
 let texture=device.create_texture(&wgpu::TextureDescriptor{label:Some("Province map"),size,mip_level_count:1,sample_count:1,dimension:wgpu::TextureDimension::D2,format:wgpu::TextureFormat::Rgba8Unorm,usage:wgpu::TextureUsages::TEXTURE_BINDING|wgpu::TextureUsages::COPY_DST,view_formats:&[]});
 queue.write_texture(wgpu::TexelCopyTextureInfo{texture:&texture,mip_level:0,origin:wgpu::Origin3d::ZERO,aspect:wgpu::TextureAspect::All},rgba,wgpu::TexelCopyBufferLayout{offset:0,bytes_per_row:Some(width*4),rows_per_image:Some(height)},size);
 Ok(texture)
}
