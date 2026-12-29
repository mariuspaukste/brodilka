//! Scenes: a quest takes the view and the people in hand for a while
//! (`scene(function() ... end)` in its Lua, `script.rs`). The bars close in,
//! the camera goes where it is sent, folk walk and speak one after another,
//! and the player looks on: nothing hunts them meanwhile.
//!
//! The scene is one thread of the script, stopped at each step until that is
//! over (`Hold`). A tap goes on to the next words; *Skip* does all that is
//! left at once, each walker where they were going, so the world is as it
//! would be had it been watched. Only a choice is still waited for.
use super::script::Mode;
use super::*;
use crate::lua::{Co, Out, Value};

/// What a scene waits for.
#[derive(Clone, Debug, PartialEq)]
pub enum Hold {
    None,
    Time(f32),
    /// words shown: whose, what, and how long yet
    Words(String, String, f32),
    /// someone on their way somewhere, and how long they may yet take
    Walk(u32, (i32, i32), f32),
    /// the camera on its way, likewise
    Camera(f32),
    Choice(Vec<String>),
}

pub struct Scene {
    pub quest: u16,
    pub(super) co: Option<Co>,
    pub hold: Hold,
    /// where the camera is held (in tiles), if not on the player
    pub cam: Option<(f32, f32)>,
    /// how dark the screen is to be, and how fast
    pub fade: (f32, f32),
    /// the plate held up over it (`bake/plates.rs`), if any
    pub pic: String,
    skip: bool,
    /// steps done, and seconds, since skipping
    steps: u32,
}

/// how far the camera may leave the player
pub const CAM_FAR: f32 = 90.0;

impl Game {
    pub fn in_scene(&self) -> bool {
        self.scene.is_some()
    }

    /// The camera's place in a scene, as `cam_target` has it.
    pub(super) fn scene_cam(&self) -> Option<(f32, f32)> {
        let (x, y) = self.scene.as_ref()?.cam?;
        let up =
            self.map.surface(x.round() as i32, y.round() as i32) * crate::render::LH + CAM_BODY;
        Some(((x - y) * 32.0, (x + y) * 16.0 - up))
    }
    /// Ease the camera along; true once it is there.
    pub(super) fn scene_cam_go(&mut self, dt: f32) {
        let (tx, ty) = self.cam_target();
        let (ex, ey) = (tx - self.camx, ty - self.camy);
        let far = ex.hypot(ey);
        // (slowing as it comes near, but never to a crawl)
        let step = (far * dt * 2.6).max(60.0 * dt).min(far);
        if far > 0.01 {
            self.camx += ex / far * step;
            self.camy += ey / far * step;
        }
    }

    /// Begin a scene of quest `k` when there is room for it.
    fn scene_start(&mut self, quest: u16, f: Value) {
        let Some(k) = self.tales.at(quest) else {
            return;
        };
        let Some(co) = self.tales.thread(k, f) else {
            return;
        };
        self.cancel_activity();
        self.win = Win::None;
        self.ents[0].path.truncate(1);
        self.ents[0].combat.target = 0;
        self.ptr_down = false;
        self.steering = false;
        self.keys = 0;
        self.pl.targeting = -1;
        self.pl.tool_target = None;
        self.scene = Some(Scene {
            quest,
            co: Some(co),
            hold: Hold::None,
            cam: None,
            fade: (0.0, 1.0),
            pic: String::new(),
            skip: false,
            steps: 0,
        });
        self.scene_on(vec![]);
        self.touch_ui();
    }
    /// Go on with it to its next step.
    fn scene_on(&mut self, vals: Vec<Value>) {
        let Some(s) = &mut self.scene else {
            return;
        };
        s.hold = Hold::None;
        s.steps += s.skip as u32;
        let (quest, steps) = (s.quest, s.steps);
        let co = s.co.take();
        let k = self.tales.at(quest);
        if let (Some(mut co), Some(k), true) = (co, k, steps < 2000) {
            if let Some(Out::Wait(_)) = self.tale_run(k, &mut co, vals, Mode::Scene) {
                if let Some(s) = &mut self.scene {
                    s.co = Some(co);
                    self.touch_ui();
                    return;
                }
            }
        }
        self.scene_over();
    }
    pub(super) fn scene_over(&mut self) {
        if let Some(s) = self.scene.take() {
            // (left dark, it clears)
            self.scene_shade = self.scene_shade.min(s.fade.0.max(self.scene_shade));
            self.touch_ui();
        }
    }

    pub(super) fn scene_tick(&mut self, dt: f32) {
        // the dark comes and goes at its pace
        let (to, by) = self.scene.as_ref().map_or((0.0, 1.0), |s| s.fade);
        let d = dt / by.max(0.05);
        self.scene_shade += (to - self.scene_shade).clamp(-d, d);
        if self.scene.is_none() {
            let busy = matches!(self.win, Win::Ctx(_))
                || self.sleep.is_some()
                || self.pl.driving.is_some()
                || self.pl.ghost;
            if !busy && !self.tales.scenes.is_empty() {
                let (q, f) = self.tales.scenes.remove(0);
                self.scene_start(q, f);
            }
            return;
        }
        for _ in 0..60 {
            // (nobody sees who walks in the dark: they are there at once)
            let dark = self.scene_shade > 0.99;
            let Some(s) = &mut self.scene else {
                return;
            };
            let dark = dark && s.fade.0 >= 1.0;
            let skip = s.skip;
            let over = match &mut s.hold {
                Hold::None => true,
                Hold::Time(t) | Hold::Words(_, _, t) => {
                    *t -= dt;
                    *t <= 0.0 || skip
                }
                Hold::Choice(_) => {
                    // (this must be answered)
                    s.skip = false;
                    false
                }
                Hold::Walk(id, at, t) => {
                    *t -= dt;
                    let (id, at, late) = (*id, *at, *t <= 0.0 || skip || dark);
                    self.scene_walked(id, at, late)
                }
                Hold::Camera(t) => {
                    *t -= dt;
                    let late = *t <= 0.0;
                    let (tx, ty) = self.cam_target();
                    if skip {
                        (self.camx, self.camy) = (tx, ty);
                    }
                    late || (tx - self.camx).hypot(ty - self.camy) < 3.0
                }
            };
            if !over {
                return;
            }
            self.scene_on(vec![]);
            if !skip {
                return;
            }
        }
    }

    /// Is walker `id` there? If it is late, it is put there.
    fn scene_walked(&mut self, id: u32, at: (i32, i32), late: bool) -> bool {
        let Some(i) = self.find(id) else {
            return true;
        };
        let (x, y) = self.ents[i].tile();
        if (x - at.0).abs().max((y - at.1).abs()) <= 1 && self.ents[i].path.is_empty() {
            return true;
        }
        if !late && !self.ents[i].path.is_empty() {
            return false;
        }
        let w = self.walker(i);
        let to = if self.map.passable_as(at.0, at.1, w) {
            Some(at)
        } else {
            self.map.nearest_open(at.0, at.1, 3)
        };
        if let Some((x, y)) = to {
            let vz = self.map.surface(x, y);
            let e = &mut self.ents[i];
            (e.x, e.y) = (x as f32, y as f32);
            e.anim.vz = vz;
            e.path.clear();
        }
        true
    }

    /// `scene:next`, `scene:skip`, `scene:pick:<n>`.
    pub(crate) fn scene_cmd(&mut self, what: &str, n: usize) {
        let Some(s) = &mut self.scene else {
            return;
        };
        match (what, &mut s.hold) {
            ("next", Hold::Words(_, _, t)) => *t = 0.0,
            ("skip", _) => {
                s.skip = true;
                s.steps = 0;
            }
            ("pick", Hold::Choice(v)) if n < v.len() => {
                let a = vec![Value::Num(n as f64 + 1.0), Value::str(&v[n])];
                self.scene_on(a);
            }
            _ => {}
        }
    }

    /// For the host: whose words, what, and what can be answered; null when
    /// no scene is on.
    pub(crate) fn scene_json(&self) -> String {
        use crate::ui::esc;
        let Some(s) = &self.scene else {
            return "null".into();
        };
        // (in the words of the world that is played in, as in a conversation)
        let t = crate::pack::t;
        let (who, words, asks) = match &s.hold {
            Hold::Words(w, said, _) => (w.as_str(), said.as_str(), vec![]),
            Hold::Choice(v) => ("", "", v.iter().map(|a| esc(&t(a))).collect()),
            _ => ("", "", vec![]),
        };
        // (whoever has a painted portrait is seen beside what they say)
        let of = (who != self.pl.name && !who.is_empty())
            .then(|| self.person(who).and_then(|i| self.portrait_of(i)))
            .flatten();
        format!(
            "[{},{},[{}],{},{}]",
            esc(&t(who)),
            esc(&t(words)),
            asks.join(","),
            esc(&s.pic),
            esc(of.as_deref().unwrap_or(""))
        )
    }
}
