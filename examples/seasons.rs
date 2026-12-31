//! seasons: how much there is to eat on an island without people, by the tenth of the year. SWING, WINTER as in the world.
use isosim_engine::settings::*; use isosim_engine::simulation::World;
fn main(){ let mut sums=[0.0;10]; let mut kept=[0.0;10]; for seed in 0..12u64 { let mut w=World::new(Settings{w:64,h:64,founders:0,parts:(1<<PARTS.len())-1},500+seed);
 for _ in 0..2*YEAR { w.step(&[]); if w.tick>=YEAR && w.tick%80==0 { let k=((w.tick%YEAR)*10/YEAR) as usize; sums[k]+=(0..w.plants.len()).map(|f| w.leaves(f)).sum::<f64>()/6.0/12.0; kept[k]+=w.season()/72.0; } } }
 println!("leaves {}", sums.iter().map(|v| format!("{v:6.0}")).collect::<String>()); println!("season {}", kept.iter().map(|v| format!("{v:6.2}")).collect::<String>()); }
