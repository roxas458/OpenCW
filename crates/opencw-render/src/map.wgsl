struct Camera { center: vec2<f32>, scale: vec2<f32>, selected: vec4<f32> };
@group(0) @binding(0) var map: texture_2d<f32>;
@group(0) @binding(1) var map_sampler: sampler;
@group(0) @binding(2) var<uniform> camera: Camera;
@group(0) @binding(3) var original: texture_2d<f32>;
struct Vertex { @builtin(position) position: vec4<f32>, @location(0) uv: vec2<f32> };
@vertex fn vs_main(@builtin(vertex_index) i: u32) -> Vertex {
 let p = vec2<f32>(f32((i << 1u) & 2u), f32(i & 2u));
 var out: Vertex;
 out.position = vec4<f32>(p * vec2<f32>(2.0,-2.0) + vec2<f32>(-1.0,1.0),0.0,1.0);
 out.uv = p;
 return out;
}
@fragment fn fs_main(in: Vertex) -> @location(0) vec4<f32> {
 let uv = camera.center + (in.uv - vec2<f32>(0.5)) * camera.scale;
 if any(uv < vec2<f32>(0.0)) || any(uv > vec2<f32>(1.0)) { return vec4<f32>(0.035,0.045,0.06,1.0); }
 let base = textureSample(map,map_sampler,uv);
 let rgb = textureSample(original,map_sampler,uv).rgb;
 if camera.selected.a > 0.5 && all(abs(rgb-camera.selected.rgb) < vec3<f32>(0.001)) {
  return vec4<f32>(min(base.rgb+vec3<f32>(0.25),vec3<f32>(1.0)),1.0);
 }
 return base;
}
