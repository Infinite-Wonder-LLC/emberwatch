const W: i32 = 480;
const H: i32 = 270;
const SEA: i32 = 158;
type Color = u32;
fn mix(a: Color, b: Color, t: f32) -> Color {
    let k = (t.clamp(0., 1.) * 256.) as u32;
    let ch = |s: u32| ((((a >> s) & 255) * (256 - k) + ((b >> s) & 255) * k) >> 8) << s;
    ch(0) | ch(8) | ch(16)
}
fn hash(x: i32, y: i32) -> i32 {
    let v = (x as u32)
        .wrapping_mul(374761393)
        .wrapping_add((y as u32).wrapping_mul(668265263));
    let v = (v ^ (v >> 13)).wrapping_mul(1274126177);
    ((v ^ (v >> 16)) & 65535) as i32
}
fn wave(x: f32) -> f32 {
    x.sin()
}
struct Scene {
    pixels: Vec<Color>,
    x: f32,
    lit: u32,
    face: i32,
}
const LAMPS: [i32; 3] = [64, 246, 415];
const POSTS: [i32; 6] = [21, 103, 184, 294, 368, 460];
// Trace a segment above the boardwalk. Each bollard is a vertical slab.
fn visible(x: f32, z: f32, lx: f32, lz: f32) -> bool {
    for p in POSTS {
        let t = (p as f32 - x) / (lx - x);
        if t > 0. && t < 1. && z + t * (lz - z) < 14. {
            return false;
        }
    }
    true
}
impl Scene {
    fn new() -> Self {
        Self {
            pixels: vec![0; (W * H) as usize],
            x: 153.,
            lit: 0,
            face: 1,
        }
    }
    fn step(&mut self, dt: f32, dir: f32) {
        if dir != 0. {
            self.face = if dir > 0. { 1 } else { -1 }
        }
        self.x = (self.x + dir * dt.clamp(0., 0.1) * 71.).clamp(10., 469.);
        for (i, p) in LAMPS.iter().enumerate() {
            if (self.x - *p as f32).abs() < 10. {
                self.lit |= 1 << i
            }
        }
    }
    fn put(&mut self, x: i32, y: i32, c: Color) {
        if (0..W).contains(&x) && (0..H).contains(&y) {
            self.pixels[(y * W + x) as usize] = c
        }
    }
    fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, c: Color) {
        for j in y.max(0)..(y + h).min(H) {
            for i in x.max(0)..(x + w).min(W) {
                self.put(i, j, c)
            }
        }
    }
    fn glow(&mut self, x: i32, y: i32, r: i32, c: Color, a: f32) {
        for j in (y - r).max(0)..(y + r + 1).min(H) {
            for i in (x - r).max(0)..(x + r + 1).min(W) {
                let k = 1. - (((i - x).pow(2) + (j - y).pow(2)) as f32).sqrt() / r as f32;
                if k > 0. {
                    let p = &mut self.pixels[(j * W + i) as usize];
                    *p = mix(*p, c, a * k * k)
                }
            }
        }
    }
    fn pine(&mut self, x: i32, y: i32, h: i32, c: Color, rim: Color) {
        self.rect(x - h / 50, y - h, 1 + h / 25, h, c);
        for j in 1..h * 9 / 10 {
            let w = (j * 9 / 50 - (j % (h / 7 + 1)) / 3 + hash(x, j) % 3).max(0);
            self.rect(x - w, y - h + j, 2 * w + 1, 1, c);
            if j % 3 != 0 {
                self.rect(
                    if x < 210 { x + w } else { x - w },
                    y - h + j,
                    1 + w / 4,
                    1,
                    rim,
                )
            }
        }
    }
    fn draw(&mut self, t: f32, hour: f32, weather: u32, rays: bool, moving: bool) {
        let phase = (hour - 6.) * std::f32::consts::PI / 12.;
        let sun = phase.sin();
        let day = (sun * 2.7 + 0.32).clamp(0., 1.);
        let dusk = (1. - sun.abs() * 2.3).max(0.);
        let storm = weather == 2;
        let snow = weather == 3;
        let wet = weather == 1 || storm;
        let cloud = match weather {
            1 => 0.55,
            2 => 0.84,
            3 => 0.45,
            4 => 0.32,
            _ => 0.,
        };
        let sx = (209. - phase.cos() * 80. * if sun < 0. { -1. } else { 1. }) as i32;
        let horizon = (sun.abs() * 16.).min(1.);
        let sy = 89 - (sun.abs() * 64.) as i32 + ((1. - horizon) * 49.) as i32;
        let tone = |n, d| mix(mix(n, d, day), 0x35435e, cloud * 0.55);
        let top = tone(0x0b1033, 0x388cbd);
        let low = mix(tone(0x47518e, 0xffefbc), 0xff9360, dusk * (1. - cloud));
        for y in 0..SEA {
            let f = y as f32 / 125.;
            let mid = mix(mix(top, low, 0.45), 0xb55984, dusk * 0.8);
            self.rect(
                0,
                y,
                W,
                1,
                if f < 0.52 {
                    mix(top, mid, f / 0.52)
                } else {
                    mix(mid, low, (f - 0.52) * 2.1)
                },
            );
        }
        for i in 0..185 {
            let x = hash(i, 1) % W;
            let y = hash(i, 2) % 98;
            let p = &mut self.pixels[(y * W + x) as usize];
            *p = mix(
                *p,
                0xfffbee,
                (1. - day) * (1. - cloud) * (0.6 + 0.35 * wave(t + i as f32)),
            );
        }
        self.glow(
            sx,
            sy,
            87,
            if sun < 0. { 0xaadcff } else { 0xffcf62 },
            0.75 * horizon,
        );
        for j in -14..=14 {
            let w = ((202 - j * j) as f32).sqrt() as i32;
            self.rect(
                sx - w,
                sy + j,
                2 * w + 1,
                1,
                if sun < 0. { 0xc9edff } else { 0xfff7bd },
            );
        }
        for i in 0..52 {
            let x = (hash(i, 6) + (t * (2. + (i % 4) as f32 + cloud * 9.)) as i32) % 640 - 100;
            let y = hash(i, 7) % 101;
            for j in 0..7 {
                let l = x + hash(i, j) % 46;
                let w = hash(j, i) % 46 + 10;
                let c = mix(top, low, y as f32 / 130.);
                self.rect(l, y - j, w, 1 + j / 3, mix(c, 0x423a64, cloud + 0.13));
                if j == 0 {
                    self.rect(l, y + 1, w, 1, mix(c, low, 0.7))
                }
            }
        }
        for layer in 0..3 {
            let c = match layer {
                0 => mix(tone(0x343764, 0x797ca3), low, 0.24),
                1 => tone(0x22284f, 0x476986),
                _ => tone(0x141e3e, 0x25516a),
            };
            for x in 0..W {
                let q = x as f32 + layer as f32 * 147.;
                let y = 108
                    + 18 * layer
                    + (wave(q * 0.032) * 17.
                        + wave(q * 0.082) * 6.
                        + wave(q * 0.22) * 2.
                        + wave(q * 0.013) * 13.) as i32
                    + hash(x, layer) % 3;
                self.rect(x, y, 1, SEA - y, c);
                if layer == 0 && y < 96 {
                    let depth = (96 - y) / 3 + hash(x, 8) % 5;
                    self.rect(x, y, 1, depth, mix(c, low, 0.65));
                }
                if layer > 0 && x % 3 == 0 {
                    self.pine(x, y + 3, 6 + hash(x, 4) % 12, c, c)
                }
            }
        }
        let dark = tone(0x10132c, 0x173d46);
        let edge = mix(dark, low, 0.21);
        for x in 0..W {
            let d = (x - 365).abs();
            let y = if x < 112 { 117 + x / 3 } else { 132 + d / 4 } + hash(x, 3) % 4;
            self.rect(x, y, 1, SEA - y, dark);
            if x % 5 == 0 && y < 155 && (x - 355).abs() > 22 {
                self.pine(x, y + 4, 12 + hash(x, 9) % 36, dark, edge)
            }
        }
        // Lighthouse and keeper's cottage
        let ivory = tone(0x525178, 0xffdeaa);
        for j in 0..54 {
            let w = 6 + j / 10;
            let c = if (j / 11) % 2 == 0 {
                ivory
            } else {
                tone(0x812f4d, 0xd54732)
            };
            self.rect(355 - w, 83 + j, w * 2, 1, dark);
            self.rect(356 - w, 83 + j, w + 2, 1, c);
            self.rect(358, 83 + j, w - 4, 1, mix(c, dark, 0.54));
        }
        self.rect(343, 81, 24, 4, dark);
        self.rect(348, 70, 14, 11, dark);
        self.rect(350, 72, 10, 8, 0xffbd54);
        self.rect(354, 57, 2, 12, dark);
        for j in 0..8 {
            self.rect(355 - j, 63 + j, j * 2 + 2, 1, dark)
        }
        for j in 0..3 {
            self.rect(352, 91 + j * 17, 3, 5, dark)
        }
        self.rect(368, 122, 30, 15, ivory);
        for j in 0..12 {
            self.rect(373 - j, 111 + j, 21 + j * 2, 1, mix(dark, 0xc04734, 0.65))
        }
        for x in [371, 381, 391] {
            self.rect(x, 126, 4, 6, 0xffc35c);
            self.glow(x, 128, 11, 0xff9539, 0.7)
        }
        let beam = wave(t * 0.74);
        for i in 0..125 {
            let x = 355 + (beam * i as f32) as i32;
            for j in -i / 13..=i / 13 {
                let p = &mut self.pixels[((76 + j + i / 14) * W + x) as usize];
                *p = mix(
                    *p,
                    0xffe898,
                    (1. - day * 0.87) * (1. - i as f32 / 125.) * 0.24,
                );
            }
        }
        self.glow(355, 76, 23, 0xffc348, 0.95);
        self.rect(353, 74, 4, 4, 0xfffee5);
        for y in SEA..H {
            let d = y - SEA;
            for x in 0..W {
                let h = hash(x / 6, y + (t * 3.) as i32);
                let offset =
                    (wave(y as f32 * 1.8 + t * 2.) * (2. + d as f32 * 0.055)) as i32 + h % 5 - 2;
                let src = (SEA - 1 - d + hash(y, (t * 3.) as i32) % 4).min(SEA - 1);
                let c = self.pixels[(src * W + (x + offset).clamp(0, W - 1)) as usize];
                let mut water = mix(c, tone(0x152457, 0x16768d), 0.38);
                if h % 17 == 0 {
                    water = mix(water, low, 0.2)
                }
                if ((x - sx + offset * 2).abs() < 4 + d / 5 && h % 3 != 0)
                    || ((x - 355 + offset).abs() < 5 && h % 4 == 0)
                {
                    water = mix(
                        water,
                        if sun < 0. && x < 340 {
                            0x9dcfff
                        } else {
                            0xffce64
                        },
                        0.62 * (1. - cloud) * if x < 340 { horizon } else { 1. },
                    )
                }
                self.put(x, y, water)
            }
        }

        if weather == 4 {
            for y in 84..220 {
                for x in 0..W {
                    let p = &mut self.pixels[(y * W + x) as usize];
                    *p = mix(
                        *p,
                        0xb6c6d6,
                        (0.43 + 0.19 * wave(x as f32 * 0.023 + y as f32 * 0.12 + t))
                            * (1. - (y - 152).abs() as f32 / 68.),
                    )
                }
            }
        }
        for (x, h) in [
            (4, 192),
            (29, 145),
            (52, 109),
            (447, 98),
            (469, 167),
            (481, 190),
        ] {
            self.pine(x, 230, h, dark, edge)
        }
        let px = self.x as i32;
        let lx = px + self.face * 11;
        // Sample illuminated mist with the same occluders as the planks.
        for (i, lamp) in [lx, 64, 246, 415].into_iter().enumerate() {
            if i > 0 && self.lit & (1 << (i - 1)) == 0 {
                continue;
            }
            let height = if i == 0 { 13. } else { 36. };
            for x in (lamp - 82).max(0)..(lamp + 83).min(W) {
                for z in 1..62 {
                    let distance =
                        ((lamp - x).pow(2) as f32 + (z as f32 - height).powi(2) * 2.).sqrt();
                    if distance < 82. && (!rays || visible(x as f32, z as f32, lamp as f32, height))
                    {
                        let p = &mut self.pixels[((222 - z) * W + x) as usize];
                        *p = mix(
                            *p,
                            0xff8637,
                            (0.54 + cloud * 0.4) * (1. - distance / 82.).powi(2),
                        );
                    }
                }
            }
        }
        for x in 0..W {
            let mut c = tone(0x392539, 0x925139);
            let solar_x = x as f32 - phase.cos() * 250.;
            if sun > 0. && (!rays || visible(x as f32, 0., solar_x, sun * 250.)) {
                c = mix(c, 0xffce76, (1. - cloud) * 0.53 * horizon)
            }
            for (i, l) in [lx, 64, 246, 415].iter().enumerate() {
                if i > 0 && self.lit & (1 << (i - 1)) == 0 {
                    continue;
                }
                let d = (x - *l).abs();
                if d < 76
                    && (!rays || visible(x as f32, 0., *l as f32, if i == 0 { 20. } else { 36. }))
                {
                    c = mix(c, 0xffad43, 0.84 * (1. - d as f32 / 76.).powi(2))
                }
            }
            for y in 222..238 {
                let grain = if x % 17 == 0 || y == 228 {
                    0.65
                } else if y > 228 {
                    0.42
                } else {
                    0.
                };
                self.put(
                    x,
                    y,
                    mix(c, 0x140f28, grain + (hash(x, y / 2) % 16) as f32 * 0.01),
                )
            }
            self.put(
                x,
                222,
                if snow {
                    0xd6eaff
                } else {
                    mix(c, low, if wet { 0.55 } else { 0.26 })
                },
            );
            self.rect(x, 238, 1, 3, dark);
            if x % 72 < 12 {
                self.rect(x, 241, 1, 29, dark)
            }
        }
        for x in POSTS {
            self.rect(x - 4, 208, 9, 19, dark);
            self.rect(x - 4, 208, 9, 3, edge);
            self.rect(x - 4, 212, 2, 14, mix(edge, 0xffaf56, 0.28))
        }
        for (i, x) in LAMPS.into_iter().enumerate() {
            self.rect(x - 2, 191, 5, 32, dark);
            self.rect(x - 6, 178, 13, 17, dark);
            self.rect(x - 8, 177, 17, 3, dark);
            self.rect(x - 2, 173, 5, 5, dark);
            let on = self.lit & (1 << i) != 0;
            self.rect(x - 4, 181, 9, 10, if on { 0xfff4a2 } else { 0x739cab });
            self.rect(x, 181, 1, 10, dark);
            if on {
                self.glow(x, 186, 49, 0xff8f20, 0.8);
                self.rect(x - 2, 183, 5, 6, 0xfffee2)
            } else {
                let y = 165 + (wave(t * 3. + i as f32) * 2.) as i32;
                self.rect(x - 2, y, 5, 1, 0x95ffff);
                self.rect(x, y - 2, 1, 5, 0xffffff);
                self.glow(x, y, 11, 0x5fffff, 0.65)
            }
        }
        let stride = if moving {
            (wave(t * 16.) * 3.) as i32
        } else {
            0
        };
        let y = 221 - stride.abs() / 2;
        let ink = 0x19162e;
        for dx in [-1, 1] {
            self.rect(px + dx * (4 + stride) - 2, y - 6, 5, 8, ink)
        }
        self.rect(px - 7, y - 17, 15, 13, ink);
        self.rect(px - 6, y - 16, 12, 10, 0xc23835);
        self.rect(px - 6, y - 16, 4, 9, 0x842340);
        self.rect(px - 8, y - 30, 17, 15, ink);
        self.rect(px - 7, y - 29, 15, 11, 0xe7512a);
        self.rect(px - 5, y - 31, 10, 3, 0xff7734);
        self.rect(px - 5 + self.face * 3, y - 26, 11, 8, ink);
        self.rect(px - 4 + self.face * 3, y - 25, 9, 6, 0xffbd76);
        self.rect(px + self.face * 5, y - 24, 2, 3, ink);
        self.rect(px - 7, y - 18, 15, 3, 0xffc345);
        self.rect(px - self.face * 11 - 4, y - 17, 9, 3, 0xf46b28);
        self.rect(px.min(lx), y - 14, 12, 4, ink);
        self.rect(lx - 3, y - 17, 7, 10, ink);
        self.glow(lx, y - 12, 38, 0xff9927, 0.77);
        self.rect(lx - 2, y - 15, 5, 6, 0xffffbb);
        for side in [0, 1] {
            for j in 0..112 {
                let x = if side == 0 { j } else { 479 - j };
                let y = 238 + j / 5 + hash(j, side) % 6;
                self.rect(x, y, 1, 40, 0x0c1225);
                self.rect(x, y - hash(j, 9) % 12, 1, 14, 0x0c1225);
                if j % 7 == 0 {
                    self.rect(x, y - 7, 2, 2, 0xfda553)
                }
            }
        }
        if storm && t % 7. < 0.21 {
            let mut x = 120;
            for y in 0..99 {
                x += hash(y, 1) % 5 - 2;
                self.rect(x, y, 2, 1, 0xedfaff)
            }
            for c in &mut self.pixels {
                *c = mix(*c, 0xceeaff, 0.35 * (1. - t % 7. / 0.21))
            }
        }
        for i in 0..if storm {
            980
        } else if wet {
            540
        } else if snow {
            330
        } else {
            38
        } {
            let v = hash(i, 55) % 55;
            let mut x = hash(i, 36);
            let mut y = hash(i, 38);
            if wet || snow {
                y = (y + (t * (v + if snow { 16 } else { 260 }) as f32) as i32) % H;
                x = (x + 960 - (t * if storm { 138. } else { 27. }) as i32
                    + (wave(t + i as f32) * 7.) as i32)
                    .rem_euclid(W);
                if snow {
                    self.rect(x, y, 1 + i % 2, 1 + i % 2, 0xeffaff)
                } else {
                    for j in 0..5 + v / 12 {
                        let u = (x - j / if storm { 2 } else { 5 }).max(0);
                        if y + j < H {
                            let p = &mut self.pixels[((y + j) * W + u) as usize];
                            *p = mix(*p, 0xace0ff, 0.38)
                        }
                    }
                }
            } else if day < 0.8 {
                x = (x % W) + (wave(t + i as f32) * 6.) as i32;
                y = 175 + y % 45 + (wave(t * 1.6 + v as f32) * 5.) as i32;
                self.glow(x, y, 5, 0xffde57, 0.5);
                self.put(x, y, 0xfff6a6)
            }
        }
        for c in &mut self.pixels {
            *c = 0xff000000 | (*c & 0xff00) | (*c >> 16) | ((*c & 255) << 16)
        }
    }
}
thread_local! {static GAME:std::cell::RefCell<Scene>=std::cell::RefCell::new(Scene::new());}
#[no_mangle]
pub extern "C" fn frame(
    t: f32,
    dt: f32,
    hour: f32,
    weather: u32,
    rays: bool,
    dir: f32,
) -> *const Color {
    GAME.with_borrow_mut(|g| {
        g.step(dt, dir);
        g.draw(t, hour, weather, rays, dir != 0.);
        g.pixels.as_ptr()
    })
}
#[no_mangle]
pub extern "C" fn state() -> u32 {
    GAME.with_borrow(|g| g.lit * 1024 + g.x as u32)
}
#[no_mangle]
pub extern "C" fn reset() {
    GAME.with_borrow_mut(|g| *g = Scene::new())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn shadow_depends_on_angle() {
        assert!(!visible(97., 0., 130., 20.));
        assert!(visible(97., 0., 130., 120.));
        assert!(visible(110., 0., 130., 20.))
    }
    #[test]
    fn walk_lights_every_beacon() {
        let mut g = Scene::new();
        for d in [-1., 1.] {
            for _ in 0..100 {
                g.step(0.1, d)
            }
        }
        assert_eq!(g.lit, 7)
    }
    #[test]
    fn cycles_render() {
        let mut g = Scene::new();
        for w in 0..5 {
            for h in [0., 6., 12., 18.] {
                g.draw(0., h, w, true, false);
                assert!(g.pixels.iter().all(|p| *p >> 24 == 255))
            }
        }
    }
}
