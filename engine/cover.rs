use super::{bridge, hash, river, Season, H, W};
const SCALE: i32 = 3;
const COLS: i32 = W / SCALE;
const ROWS: i32 = H / SCALE;
const COUNT: usize = (COLS * ROWS) as usize;
#[derive(Clone, Copy)]
pub struct Fall {
    pub x: i32,
    pub y: i32,
    pub tint: u32,
    pub age: f32,
    pub life: f32,
}
impl Fall {
    pub fn position(&self) -> (i32, i32) {
        let remaining = (self.life - self.age).max(0.);
        let sway = (remaining * 5.).sin() * 5.;
        (
            self.x + (remaining * 13. + sway) as i32,
            self.y - (remaining * 53.) as i32,
        )
    }
}
#[derive(Default)]
pub struct Cell {
    pub snow: f32,
    pub leaf: u32,
    pub life: f32,
}
pub struct Cover {
    pub cells: Vec<Cell>,
    pub air: Vec<Fall>,
    seed: i32,
    carry: f32,
    pub depth: u32,
    pub leaves: u32,
}
impl Cover {
    pub fn new() -> Self {
        Self {
            cells: (0..COUNT).map(|_| Cell::default()).collect(),
            air: Vec::new(),
            seed: 0,
            carry: 0.,
            depth: 0,
            leaves: 0,
        }
    }
    pub fn at(&self, x: i32, y: i32) -> &Cell {
        &self.cells[((y.clamp(0, H - 1) / SCALE) * COLS + x.clamp(0, W - 1) / SCALE) as usize]
    }
    fn settle(&mut self, f: Fall) {
        let (cx, cy) = (f.x / SCALE, f.y / SCALE);
        if f.tint != 0 {
            let c = &mut self.cells[(cy * COLS + cx) as usize];
            c.leaf = f.tint;
            c.life = 13. + (hash(cx, cy) % 13) as f32;
            return;
        }
        // A flake represents a small patch of powder around its impact.
        for y in (cy - 4).max(0)..(cy + 5).min(ROWS) {
            for x in (cx - 4).max(0)..(cx + 5).min(COLS) {
                let strength = (1. - super::dist(x - cx, y - cy) as f32 / 20.).max(0.);
                let c = &mut self.cells[(y * COLS + x) as usize];
                c.snow = (c.snow + strength * 0.26).min(1.)
            }
        }
    }
    pub fn disturb(&mut self, x: i32, y: i32) {
        let c = &mut self.cells[((y / SCALE) * COLS + x / SCALE) as usize];
        c.snow *= 0.25;
        c.leaf = 0;
        c.life = 0.;
    }
    pub fn advance(&mut self, dt: f32, s: Season, weather: u32, hour: f32) {
        let dt = dt.clamp(0., 0.1);
        let sun = ((hour - 6.) * std::f32::consts::PI / 12.).sin().max(0.);
        let rain = matches!(weather, 1 | 2);
        let melt = if weather == 3 {
            0.
        } else if rain {
            0.33
        } else {
            (match s {
                Season::Winter => 0.,
                Season::Spring => 0.10,
                Season::Summer => 0.27,
                Season::Autumn => 0.06,
            }) + sun * 0.16
        };
        let mut total = 0.;
        self.leaves = 0;
        for (i, c) in self.cells.iter_mut().enumerate() {
            if c.snow > 0. {
                let exposure =
                    0.68 + (hash(i as i32 % COLS / 3, i as i32 / COLS / 3) % 64) as f32 * 0.01;
                c.snow = (c.snow - melt * exposure * dt).max(0.);
                total += c.snow
            }
            if c.leaf != 0 {
                c.life -= dt * if rain { 6. } else { 1. };
                if c.life <= 0. {
                    c.leaf = 0
                } else {
                    self.leaves += 1
                }
            }
        }
        self.depth = (100. * total / COUNT as f32).round() as u32;
        for i in (0..self.air.len()).rev() {
            self.air[i].age += dt;
            if self.air[i].age >= self.air[i].life {
                let f = self.air.swap_remove(i);
                if bridge(f.y) || (f.x - river(f.y)).abs() > 21 {
                    self.settle(f)
                }
            }
        }
        let rate = if weather == 3 {
            480.
        } else if s == Season::Autumn {
            85.
        } else if s == Season::Spring {
            32.
        } else {
            0.
        };
        self.carry += rate * dt;
        while self.carry >= 1. {
            self.carry -= 1.;
            self.seed = self.seed.wrapping_add(1);
            let n = self.seed;
            let tint = if weather == 3 {
                0
            } else if s == Season::Spring {
                0xffb9d7
            } else {
                [0xffbc32, 0xeb5622, 0xa92d21, 0xff8827][(n & 3) as usize]
            };
            self.air.push(Fall {
                x: hash(n, 11) % W,
                y: hash(n, 87) % H,
                tint,
                age: 0.,
                life: 0.32 + (hash(n, 67) % 95) as f32 / 100.,
            })
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn powder_persists_on_cold_nights_and_thaws_in_sun() {
        let mut c = Cover::new();
        for _ in 0..90 {
            c.advance(0.1, Season::Winter, 3, 0.)
        }
        assert!(c.depth > 75);
        for _ in 0..20 {
            c.advance(0.1, Season::Winter, 0, 0.)
        }
        let frozen = c.depth;
        for _ in 0..30 {
            c.advance(0.1, Season::Winter, 0, 0.)
        }
        assert_eq!(frozen, c.depth);
        for _ in 0..25 {
            c.advance(0.1, Season::Spring, 0, 12.)
        }
        assert!(c.depth > 0 && c.depth < frozen);
        for _ in 0..40 {
            c.advance(0.1, Season::Spring, 0, 12.)
        }
        assert_eq!(c.depth, 0)
    }
    #[test]
    fn litter_stays_after_autumn_then_washes_away() {
        let mut c = Cover::new();
        for _ in 0..70 {
            c.advance(0.1, Season::Autumn, 0, 12.)
        }
        assert!(c.leaves > 300);
        for _ in 0..20 {
            c.advance(0.1, Season::Summer, 0, 12.)
        }
        assert!(c.leaves > 300);
        for _ in 0..50 {
            c.advance(0.1, Season::Summer, 1, 12.)
        }
        assert_eq!(c.leaves, 0)
    }
}
