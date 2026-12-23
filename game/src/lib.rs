use starforge_engine::{
    ecs::{TransformComp, World},
    input::InputState,
    render::{Landscape, LandscapeBounce, LandscapeShadows, ShadowCaster},
    sprite_relief::SpriteRelief,
    weather_controller as weather, FrameTime, GameAction, GamePlugin, SceneEnterReason,
};
use starforge_schema::{Project, Scene};
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace=window,js_name=showReadings)]
    fn report(
        hour: f32,
        snow: f32,
        water: f32,
        leaves: f32,
        tracks: usize,
        collected: u32,
        rain: f32,
        flakes: f32,
    );
}

#[derive(Default)]
struct Crossing {
    collected: u32,
    elapsed: f32,
}

fn position(w: &World, name: &str) -> [f32; 3] {
    w.get::<TransformComp>(w.find_by_name(name).expect("CDK entity"))
        .expect("entity position")
        .position
}

impl GamePlugin for Crossing {
    fn on_scene_enter(&mut self, w: &mut World, _: &Scene, _: SceneEnterReason) {
        *self = Self::default();
        let terrain = w.find_by_name("ground").unwrap();
        w.insert(
            terrain,
            Landscape {
                seconds: 0.,
                water: [8., 92., 124.].map(|n: f32| ((n / 255. + 0.055) / 1.055).powf(2.4)),
                glint: [0.26, 0.81, 0.96],
                reflection: None,
            },
        );
        w.insert(
            terrain,
            SpriteRelief {
                map: "relief".into(),
            },
        );
        let wisp = w.find_by_name("wisp").unwrap();
        let casters = [
            (825., 347., 22., 0.64),
            (501., 479., 19., 0.53),
            (904., 543., 28., 0.75),
            (1022., 476., 30., 0.96),
            (757., 299., 12., 1.3),
            (1084., 460., 10., 1.3),
            (1140., 331., 10., 1.5),
            (367., 643., 12., 1.5),
        ]
        .map(|(x, y, r, height)| ShadowCaster {
            center: [x / 83.6 - 10., 5.625 - y * 11.25 / 940.],
            radius: r / 83.6,
            height,
        });
        w.insert(
            wisp,
            LandscapeShadows {
                elevation: 1.28,
                half_width: 0.23,
                casters,
            },
        );
        w.insert(
            wisp,
            LandscapeBounce {
                strength: 0.85,
                reach: 1.25,
            },
        );
    }
    fn fixed_tick(&mut self, w: &mut World, _: &Project, _: &InputState, dt: f32) -> GameAction {
        self.elapsed += dt;
        let [x, y, _] = position(w, "keeper");
        let t = self.elapsed;
        let wisp = w.find_by_name("wisp").unwrap();
        w.get_mut::<TransformComp>(wisp).unwrap().position = [
            x + 0.78 * (t * 1.65).cos(),
            y + 0.52 + 0.52 * (t * 1.65).sin(),
            1.2,
        ];
        for (i, name) in ["ember0", "ember1", "ember2"].iter().enumerate() {
            let flag = 1 << i;
            if self.collected & flag == 0 {
                let [a, b, _] = position(w, name);
                if (x - a).hypot(y - b) < 0.9 {
                    self.collected |= flag
                }
            }
            if self.collected & flag != 0 {
                let id = w.find_by_name(name).unwrap();
                let angle = t * 2. + i as f32 * 2.094;
                w.get_mut::<TransformComp>(id).unwrap().position =
                    [x + angle.cos() * 0.66, y + angle.sin() * 0.4, 1.1];
            }
        }
        GameAction::None
    }
    fn frame_tick(&mut self, w: &mut World, _: FrameTime) {
        let id = w.find_by_name("ground").unwrap();
        w.get_mut::<Landscape>(id).unwrap().seconds = self.elapsed;
        let [x, y, _] = position(w, "keeper");
        let g = weather::ground_at(w, [x, y]).unwrap();
        report(
            weather::sunlight(w).unwrap().hour,
            g.cover,
            g.wetness,
            weather::vegetation(w).unwrap().leaves,
            weather::tracks(w).map_or(0, |s| s.contacts().count()),
            self.collected.count_ones(),
            g.rain,
            g.snowfall,
        );
    }
    fn on_project_reload(&mut self, _: &mut World) {
        *self = Self::default()
    }
}

#[wasm_bindgen(start)]
pub fn launch() {
    starforge_engine::platform::start_browser_game(Crossing::default());
}
