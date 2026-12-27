pub const VERSION: &str = env!("CARGO_PKG_VERSION");
#[derive(Debug, Clone, Copy, Default)]
pub struct Camera { pub center: [f32;2], pub zoom: f32 }
impl Camera {
 pub fn new()->Self { Self {center:[0.5,0.5],zoom:1.0} }
 pub fn pan(&mut self,delta:[f32;2]) { for i in 0..2 {self.center[i]=(self.center[i]+delta[i]/self.zoom).clamp(0.0,1.0);} }
 pub fn scale(&mut self,factor:f32) { if factor.is_finite() && factor>0.0 {self.zoom=(self.zoom*factor).clamp(1.0,64.0);} }
}
