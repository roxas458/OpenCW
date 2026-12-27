#[derive(Debug, Default)]
pub struct Clock { hours:u64, paused:bool }
impl Clock {
 pub fn hours(&self)->u64 {self.hours}
 pub fn pause(&mut self,value:bool){self.paused=value;}
 pub fn tick(&mut self){if !self.paused {self.hours=self.hours.saturating_add(1);}}
}
#[cfg(test)] mod tests {use super::*; #[test] fn pause(){let mut c=Clock::default();c.tick();c.pause(true);c.tick();assert_eq!(c.hours(),1);}}
