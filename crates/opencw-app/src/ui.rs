use egui::{Color32,Context,RichText};
#[derive(Clone,Debug,Default)]
pub struct ProvincePanel { pub id:u32,pub province:String,pub state:String,pub country:String,pub tag:String,pub kind:String,pub flag:Option<egui::TextureId> }
#[derive(Clone,Copy,Debug,Default)]
pub struct RuntimeStats { pub frame_ms:f32,pub cpu_threads:usize,pub map_bytes:u64,pub texture_bytes:u64 }
pub fn draw_side_panel(ctx:&Context,selected:Option<&ProvincePanel>,stats:RuntimeStats,russian:bool){
 egui::SidePanel::right("province_inspector").resizable(true).default_width(300.0).show(ctx,|ui|{
  ui.heading(if russian{"Информация о провинции"}else{"Province Inspector"});ui.separator();
  if let Some(p)=selected {
   if let Some(flag)=p.flag {ui.image((flag,[64.0,40.0]));}
   ui.label(RichText::new(&p.country).strong().size(20.0));
   ui.label(format!("{}: {}",if russian{"Тег"}else{"Tag"},p.tag));ui.separator();
   egui::Grid::new("province_details").num_columns(2).show(ui,|ui|{
    ui.label(if russian{"Провинция"}else{"Province"});ui.label(format!("{} ({})",p.province,p.id));ui.end_row();
    ui.label(if russian{"Регион"}else{"State"});ui.label(&p.state);ui.end_row();
    ui.label(if russian{"Тип"}else{"Type"});ui.label(&p.kind);ui.end_row();
   });
  } else {ui.colored_label(Color32::GRAY,if russian{"Выберите провинцию на карте"}else{"Select a province on the map"});}
  ui.separator();ui.collapsing(if russian{"Производительность"}else{"Performance"},|ui|{
   ui.label(format!("Frame: {:.2} ms",stats.frame_ms));ui.label(format!("CPU threads: {}",stats.cpu_threads));
   ui.label(format!("Map data: {:.1} MiB",stats.map_bytes as f64/1048576.0));
   ui.label(format!("GPU texture estimate: {:.1} MiB",stats.texture_bytes as f64/1048576.0));
  });
 });
}
