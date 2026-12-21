//! E-0193b FUN_6f3844e0: the sprite is anchored 6→6 at the console origin.
//! The separately allocated top-center control is not the model's bounds.
//! E-0130 / E-0235: consume the skin MDX's unanimated frame plane in UI
//! coordinates. E-0313 E1: project the time token against game milliseconds.
//! The 6f3b5ed0 sequence selector is unproven. Never substitute a static
//! image for the rotating sphere or sample an arbitrary sequence.

use super::*;
use crate::math::softfloat::{int_to_f32,soft_div,soft_mul,soft_add};
use crate::world_runtime::fx_env::daynight::{DayNightState, EVT_TIME_WRAP};
use crate::world_state::ClockSnapshot;

pub struct IndicatorFrame {
    pub model: String,
    pub texture: String,
    bounds: [f32;4],
    uv: [f32;4],
    mode: u8,
}

impl IndicatorFrame {
    fn from_model(model:String, data:&crate::model::MdlxModel) -> Option<Self> {
        for (index, geo) in data.geosets.iter().enumerate() {
            let [a,b,c,d]=geo.positions.as_slice() else {continue};
            if geo.indices != [0,1,2,3,2,1] || a[0]!=b[0] || c[0]!=d[0] ||
                a[1]!=c[1] || b[1]!=d[1] || a[0]>=c[0] || a[1]<=b[1] ||
                geo.positions.iter().any(|v| v[2]!=a[2]) ||
                data.geoset_animations.iter().any(|g| g.geoset_id==index as u32) {continue}
            let [id]=geo.matrix_nodes.as_slice() else {continue};
            let Some(bone)=data.bones.iter().find(|b| b.node.object_id==*id) else {continue};
            let node=&bone.node;
            if node.parent_id!=u32::MAX || node.translation.is_some() || node.scale.is_some() || node.rotation.is_some() {continue}
            let [layer]=data.materials.get(geo.material_index() as usize)?.layers.as_slice() else {continue};
            if layer.filter_mode!=1 || layer.flipbook.is_some() || layer.alpha_track.is_some() ||
                layer.alpha_f32!=1.0 || layer.tex_anim_id()!=u32::MAX {continue}
            let texture=data.textures.get(layer.texture_id as usize)?;
            if texture.flags!=0 || texture.replaceable!=0 || texture.path.is_empty(){continue}
            let [tl,bl,tr,br]=geo.uv_sets.get(layer.uv_set_id() as usize)?.as_slice() else {continue};
            if tl[0]!=bl[0] || tl[1]!=tr[1] || tr[0]!=br[0] || bl[1]!=br[1] {continue}
            return Some(Self{model,texture:texture.path.clone(),bounds:[a[0],a[1],d[0],d[1]],uv:[tl[0],tl[1],br[0],br[1]],mode:layer.filter_mode as u8})
        }
        None
    }
    pub fn bounds(&self)->[f32;4]{self.bounds}

    pub(super) fn append(&self,list:&mut DrawList,scale:UiScale,height:f32){
        let [l,t,r,b]=self.bounds;
        list.quads.push(crate::render::frameui::DrawQuad{
            dst:[l*scale.x,height-t*scale.y,r*scale.x,height-b*scale.y],
            uv:self.uv,uv_corners:None,texture:list.textures.len() as u32,
            color:[1.;4],frame_alpha:1.,z:None,
        });
        list.textures.push(self.texture.clone());
        list.texture_flags.push(crate::render::ui_texture_flags(false));
        list.texture_modes.push(self.mode);
    }
}

#[derive(Debug,Clone,Copy,PartialEq)]
pub struct ClockReading {
    pub hours:f32,
    pub is_day:bool,
    pub paused:bool,
}

#[derive(Default)]
pub(super) struct Indicator {
    pub(super) frame:Option<IndicatorFrame>,
    last:Option<(i32,f32,ClockReading)>,
}

impl HudRuntime {
    pub(super) fn load_indicator_frame(&mut self)->Option<IndicatorFrame>{
        let crate::assetreg::ResolveOutcome::Hit(name)=self.skins.as_mut()?.resolve("TimeOfDayIndicator") else {return None};
        let path=std::path::Path::new(&name).with_extension("mdx");
        let path=path.to_str()?;
        let model=crate::model::parse(&self.read_bytes(path).ok()?).ok()?;
        IndicatorFrame::from_model(path.to_owned(),&model)
    }

    pub fn indicator_frame(&self)->Option<&IndicatorFrame>{ self.indicator.frame.as_ref() }

    pub fn clock_reading(&self)->Option<ClockReading>{self.indicator.last.map(|v|v.2)}

    /// Read-only projection. A changed TIME_OF_DAY or a rewound game clock
    /// supersedes extrapolation. No wall time and no writeback into the VM.
    pub fn sync_clock(&mut self,clock:&ClockSnapshot,source:&DayNightState){
        let rate=source.driver_token.as_ref().map(|t|t.rate);
        let paused=clock.session_paused || clock.paused_flag_22bc!=0 || source.suspend_flags!=0 || rate.is_none();
        let mut state=DayNightState::new();
        state.constants=source.constants;
        state.time_of_day=source.time_of_day;
        if let Some((ms,base,prev))=self.indicator.last {
            if ms<=clock.game_ms && base.to_bits()==source.time_of_day.to_bits(){
                state.time_of_day=prev.hours;
                if let Some(rate)=rate.filter(|_|!paused && !prev.paused && ms!=clock.game_ms){
                    let elapsed=soft_div(int_to_f32(clock.game_ms.saturating_sub(ms)),1000.);
                    state.time_of_day=soft_add(prev.hours,soft_mul(rate,elapsed));
                    if state.time_of_day>=state.constants.day_hours {
                        state.dispatch_event(EVT_TIME_WRAP);
                    }
                }
            }
        }
        state.classify_day_night();
        let reading=ClockReading{hours:state.time_of_day,is_day:state.is_day!=0,paused};
        self.indicator.last=Some((clock.game_ms,source.time_of_day,reading));
    }
}
