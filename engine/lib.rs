mod cover;
const W: i32 = 480;
const H: i32 = 270;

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

const FENCES: [(i32, i32); 4] = [(41, 116), (126, 116), (351, 114), (216, 239)];
const HOMES: [(i32, i32); 3] = [(103, 86), (398, 86), (211, 224)];
const LAMPS: [(i32, i32); 3] = [(103, 112), (398, 112), (176, 202)];
const N: usize = (W * H) as usize;
fn river(y: i32) -> i32 {
    310 + (wave(y as f32 * 0.037) * 13.) as i32
}
fn bridge(y: i32) -> bool {
    (130..=154).contains(&y)
}
fn dist(x: i32, y: i32) -> i32 {
    x * x + y * y
}
#[derive(Clone, Copy, PartialEq, Eq)]
enum Season {
    Winter,
    Spring,
    Summer,
    Autumn,
}
impl Season {
    fn color(self, palette: [u32; 4]) -> u32 {
        palette[self as usize]
    }
}
struct Scene {
    cover: cover::Cover,
    pixels: Vec<Color>,
    height: Vec<u8>,
    trees: Vec<(i32, i32, i32)>,
    x: f32,
    y: f32,
    lit: u32,
    face: i32,
    tracks: std::collections::VecDeque<(i32, i32)>,
}
impl Scene {
    fn new() -> Self {
        let mut trees = vec![
            (49, 95, 46),
            (155, 75, 46),
            (201, 104, 58),
            (253, 76, 52),
            (268, 123, 39),
            (360, 68, 45),
            (450, 111, 55),
            (83, 205, 54),
            (126, 235, 49),
            (268, 224, 45),
            (351, 210, 51),
            (416, 224, 57),
            (57, 159, 36),
            (225, 47, 38),
        ];
        for i in 0..24 {
            let x = i * 21;
            trees.push((x, 18 + hash(i, 3) % 24, 38 + hash(i, 4) % 19));
            trees.push((x, 278 + hash(i, 6) % 16, 36 + hash(i, 8) % 18));
        }
        for i in 0..9 {
            for x in [8, 472] {
                trees.push((x, i * 30 + 31, 41 + hash(i, x) % 19))
            }
        }
        trees.sort_by_key(|p| p.1);
        let mut height = vec![0; N];
        for &(x, y, h) in &trees {
            for j in -10..=10 {
                for i in -11..=11 {
                    if (0..W).contains(&(x + i)) && (0..H).contains(&(y + j)) {
                        let d = dist(i, j);
                        if d < 115 {
                            height[((y + j) * W + x + i) as usize] = (h * (120 - d) / 120) as u8
                        }
                    }
                }
            }
        }
        for (x, y) in HOMES {
            for j in y - 34..=y {
                for i in x - 29..=x + 29 {
                    height[(j * W + i) as usize] = 32
                }
            }
        }
        Self {
            cover: cover::Cover::new(),
            pixels: vec![0; N],
            height,
            trees,
            x: 216.,
            y: 143.,
            lit: 0,
            face: 1,
            tracks: Default::default(),
        }
    }
    fn open(&self, x: i32, y: i32) -> bool {
        (22..459).contains(&x)
            && (37..253).contains(&y)
            && (bridge(y) || (river(y) - x).abs() > 22)
            && self.height[(y * W + x) as usize] < 19
            && dist(x - 380, y - 196) > 121
            && !FENCES
                .iter()
                .any(|&(a, b)| (a - 2..=a + 36).contains(&x) && (b - y).abs() < 5)
    }
    fn step(&mut self, dt: f32, dx: f32, dy: f32) {
        let speed = dt.clamp(0., 0.08) * 75. / (dx * dx + dy * dy).sqrt().max(1.);
        if dx != 0. {
            self.face = if dx > 0. { 1 } else { -1 }
        }
        let (x, y) = (self.x + dx * speed, self.y + dy * speed);
        if self.open(x as i32, self.y as i32) {
            self.x = x
        }
        if self.open(self.x as i32, y as i32) {
            self.y = y
        }
        let (x, y) = (self.x as i32, self.y as i32);
        if self
            .tracks
            .back()
            .is_none_or(|&(i, j)| dist(x - i, y - j) > 36)
        {
            self.cover.disturb(x, y);
            self.tracks.push_back((x, y));
            if self.tracks.len() > 26 {
                self.tracks.pop_front();
            }
        }
        for (i, (a, b)) in LAMPS.into_iter().enumerate() {
            if dist(x - a, y - b) < 225 {
                self.lit |= 1 << i
            }
        }
    }
    // Intersect a rising ray with the village height field every three pixels.
    fn clear(&self, x: i32, y: i32, dx: f32, dy: f32, rise: f32, count: i32) -> bool {
        for k in 1..=count {
            let i = x + (dx * k as f32) as i32;
            let j = y + (dy * k as f32) as i32;
            if !(0..W).contains(&i) || !(0..H).contains(&j) {
                break;
            }
            if self.height[(j * W + i) as usize] as f32 > rise * k as f32 {
                return false;
            }
        }
        true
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

    fn oval(&mut self, x: i32, y: i32, w: i32, h: i32, c: Color) {
        for j in -h..=h {
            let r = (w as f32 * (1. - (j * j) as f32 / (h * h + 1) as f32).sqrt()) as i32;
            self.rect(x - r, y + j, 2 * r + 1, 1, c)
        }
    }
    fn tree(&mut self, x: i32, y: i32, h: i32, s: Season) {
        self.oval(
            x,
            y,
            13,
            4,
            s.color([0x869bbe, 0x418949, 0x336343, 0x995737]),
        );
        self.rect(x - 4, y - 19, 8, 19, 0x362441);
        self.rect(x - 2, y - 17, 3, 16, 0x92574a);
        let base = s.color([0x21446a, 0x216252, 0x114940, 0x793640]);
        let leaf = s.color([0x35686a, 0x75b854, 0x3d9551, 0xe16a33]);
        let cap = s.color([0x699e93, 0xc6df6a, 0x92c84c, 0xffb844]);
        if s != Season::Winter && x % 3 != 0 && self.cover.at(x, y - h / 2).snow < 0.1 {
            for (a, b, r) in [(0, 0, 17), (-11, -6, 11), (10, -5, 11), (0, -14, 14)] {
                let yy = y - h / 2 + b;
                self.oval(x + a, yy, r, r - 1, base);
                self.oval(x + a - 1, yy - 3, r - 1, r - 3, leaf);
                for i in 0..18 {
                    let u = hash(i, x + a) % (r * 2) - r;
                    let v = hash(y + b, i) % r - r;
                    if dist(u, v) < r * r {
                        self.oval(
                            x + a + u,
                            yy + v,
                            3,
                            2,
                            if s == Season::Spring && i % 3 == 0 {
                                0xffb7cf
                            } else {
                                cap
                            },
                        )
                    }
                }
            }
        } else {
            for k in 0..4 {
                let r = h / 3 - k * 3;
                let yy = y - 8 - k * (h - 13) / 4;
                for j in 0..=r + 4 {
                    let w = (r - j * 3 / 4).max(0);
                    for u in -w..=w {
                        let v = yy - j - u.abs() / 4 + hash(u / 3, x) % 3;
                        let shade = if j < 3 {
                            base
                        } else if j < 7 + hash(u / 4, y) % 4 || u > w / 2 {
                            leaf
                        } else {
                            cap
                        };
                        let snow = self.cover.at(x + u, v).snow;
                        self.rect(
                            x + u,
                            v,
                            1,
                            2,
                            if shade == base {
                                base
                            } else {
                                mix(
                                    shade,
                                    if shade == cap { 0xf5fcff } else { 0x85b5d9 },
                                    snow * 1.45,
                                )
                            },
                        )
                    }
                }
            }
        }
    }
    fn home(&mut self, x: i32, y: i32, t: f32, id: usize) {
        let ink = 0x39283e;
        self.rect(x - 31, y - 32, 62, 34, ink);
        for j in 0..6 {
            self.rect(
                x - 29,
                y - 30 + j * 5,
                58,
                4,
                if j % 2 == 0 { 0xb65c44 } else { 0xd18051 },
            )
        }
        for a in [-27, 25, -8, 6] {
            self.rect(x + a, y - 27, 3, 28, 0x603646)
        }
        self.rect(x - 6, y - 17, 12, 18, ink);
        self.rect(x - 4, y - 15, 8, 15, 0x764035);
        self.rect(x + 2, y - 8, 2, 2, 0xffda69);
        self.rect(x - 10, y + 1, 20, 3, 0x836079);
        for a in [-18, 18] {
            self.rect(x + a - 7, y - 21, 14, 15, ink);
            self.rect(x + a - 5, y - 19, 10, 11, 0xffb337);
            self.rect(x + a - 4, y - 18, 8, 7, 0xffed90);
            self.rect(x + a - 1, y - 19, 2, 11, ink);
            self.rect(x + a - 5, y - 15, 10, 2, ink);
            self.rect(
                x + a - 8,
                y - 7,
                16,
                2,
                mix(0x764035, 0xe6faff, self.cover.at(x + a, y - 7).snow),
            );
        }
        let tile = [0xb13f43, 0x397885, 0x8f4770][id];
        for j in 0..30 {
            let w = 36 - j / 3;
            self.rect(x - w, y - 25 - j, 2 * w, 1, ink);
            if j > 2 {
                for i in -w + 2..w - 2 {
                    let mut c = if (j % 5 == 0) || ((i + j / 5 * 3) % 8 == 0) {
                        mix(tile, ink, 0.36)
                    } else {
                        tile
                    };
                    if j > 4 + hash(i / 5, x) % 6 {
                        c = mix(
                            c,
                            if j < 12 || i > w - 8 {
                                0x9cbfdf
                            } else {
                                0xf7feff
                            },
                            self.cover.at(x + i, y - 25 - j).snow * 1.5,
                        )
                    }
                    self.put(x + i, y - 25 - j, c)
                }
            }
        }
        self.rect(
            x - 28,
            y - 56,
            56,
            4,
            mix(0x753549, 0xffffff, self.cover.at(x, y - 56).snow),
        );
        self.rect(x + 14, y - 64, 9, 20, 0x794253);
        self.rect(x + 12, y - 66, 13, 4, ink);
        for i in 0..7 {
            let f = (t * 9. + (i * 5) as f32) % 35.;
            self.oval(
                x + 18 + (f * 0.31 + wave(f * 0.3) * 2.) as i32,
                y - 69 - f as i32,
                2 + i % 3,
                2,
                0xcad6eb,
            )
        }
    }

    fn ground(&mut self, t: f32, s: Season) {
        let grass = s.color([0x88a99c, 0x8bc957, 0x6fb049, 0xcda24d]);
        let shade = s.color([0x628578, 0x56a057, 0x43894c, 0xb57542]);
        let road = s.color([0xbd9271, 0xecc38b, 0xe9b679, 0xe9b96b]);
        for y in 0..H {
            let center = river(y);
            for x in 0..W {
                let h = hash(x, y);
                let d = (x - center).abs();
                let mut c = if hash(x / 8, y / 6) % 7 == 0 {
                    mix(grass, shade, 0.28)
                } else {
                    grass
                };
                let path = (y - 142 - (wave(x as f32 * 0.04) * 4.) as i32).abs() < 10 + h % 3
                    || (y < 143 && y > 79 && ((x - 103).abs() < 10 || (x - 398).abs() < 10))
                    || (143..207).contains(&y) && (x - 176).abs() < 9;
                if path {
                    c = if h % 12 == 0 {
                        mix(road, grass, 0.42)
                    } else {
                        road
                    }
                } else if h % 47 == 0 {
                    c = shade
                }
                if d < 24 + h % 2 {
                    c = if d > 19 {
                        0x606083
                    } else if s == Season::Winter {
                        if (x + y * 2) % 29 < 2 {
                            0xbdeaff
                        } else {
                            0x73bbdf
                        }
                    } else if (hash(x / 7, y) + (t * 4.) as i32) % 17 == 0 {
                        0x8ee5eb
                    } else if d > 15 {
                        0x2b7399
                    } else {
                        0x399fbb
                    };
                }
                if d > 22 {
                    let cell = self.cover.at(x, y);
                    let powder = (cell.snow * 1.45 - (h % 13) as f32 * 0.012).max(0.);
                    if cell.leaf != 0 && (x % 3 != 0 || y % 3 == 1) {
                        c = if y % 3 == 2 {
                            mix(cell.leaf, 0x542430, 0.5)
                        } else {
                            cell.leaf
                        }
                    }
                    c = mix(
                        c,
                        if path {
                            0xbec4dc
                        } else if c == shade {
                            0xa4c6e5
                        } else {
                            0xdff3ff
                        },
                        powder,
                    )
                }
                self.put(x, y, c)
            }
        }
        for i in 0..720 {
            let x = hash(i, 79) % W;
            let y = hash(i, 34) % H;
            if self.pixels[(y * W + x) as usize] != grass {
                continue;
            }
            if i % 5 == 0 {
                self.oval(x, y, 4, 2, shade);
                self.oval(
                    x - 1,
                    y - 2,
                    3,
                    2,
                    mix(0x979083, 0xffffff, self.cover.at(x, y).snow),
                );
            } else {
                self.rect(x, y - 2, 1, 3, shade);
                self.rect(x + 2, y - 1, 1, 2, shade);
                if i % 3 == 0 {
                    self.rect(
                        x - 1,
                        y - 3,
                        3,
                        2,
                        s.color([0xffffff, 0xff89b4, 0xffef73, 0xf75a24]),
                    )
                }
            }
        }
        for x in 270..347 {
            self.rect(x, 127, 1, 32, 0x492d40);
            if x % 6 != 0 {
                self.rect(x, 129, 1, 27, if x % 6 == 1 { 0xf6b374 } else { 0xb86946 })
            }
        }
        for y in [127, 155] {
            self.rect(270, y, 77, 4, 0x794352);
            self.rect(
                270,
                y,
                77,
                1,
                mix(0xffc079, 0xffffff, self.cover.at(311, y).snow),
            );
            for x in (270..348).step_by(15) {
                self.rect(x, y - 5, 5, 10, 0x532f40);
                self.rect(x, y - 6, 5, 3, 0xf7ddba)
            }
        }
        for x in 271..346 {
            for y in 131..155 {
                let cell = self.cover.at(x, y);
                let p = &mut self.pixels[(y * W + x) as usize];
                if cell.leaf != 0 && x % 3 != 0 {
                    *p = cell.leaf
                }
                *p = mix(
                    *p,
                    0xf6fcff,
                    cell.snow * if x % 6 == 0 { 0.25 } else { 0.8 },
                )
            }
        }
        {
            for i in 0..self.tracks.len() {
                let (x, y) = self.tracks[i];
                if (x - river(y)).abs() > 25 && self.cover.at(x, y).snow > 0.08 {
                    self.rect(x - 2 + 4 * (i as i32 % 2), y, 3, 2, 0x879abd)
                }
            }
        }
    }
    fn draw(&mut self, t: f32, hour: f32, weather: u32, rays: bool, moving: bool, s: Season) {
        let storm = weather == 2;
        let wet = storm || weather == 1;
        let snow = weather == 3;
        let phase = (hour - 6.) * std::f32::consts::PI / 12.;
        let sun = phase.sin();
        let day = (sun * 2.4 + 0.38).clamp(0., 1.);
        let dusk = (1. - sun.abs() * 3.).max(0.);
        let px = self.x as i32;
        let py = self.y as i32;
        let lx = px + self.face * 11;
        self.ground(t, s);
        if self.cover.depth > 42 {
            self.oval(380, 199, 14, 4, 0x96afd4);
            for (y, r) in [(190, 10), (176, 8)] {
                self.oval(380, y, r + 1, r + 1, 0x6681ad);
                self.oval(380, y, r, r, 0xffffff);
            }
            self.rect(371, 181, 18, 3, 0xdd3533);
            self.rect(385, 183, 3, 7, 0xc52a39);
            self.rect(370, 168, 20, 3, 0x212540);
            self.rect(374, 160, 12, 9, 0x282742);
            self.rect(374, 165, 12, 2, 0xe54636);
            for x in [377, 383] {
                self.rect(x, 174, 2, 2, 0x302643)
            }
            self.rect(380, 177, 6, 2, 0xff8725);
            for y in [188, 193] {
                self.rect(379, y, 2, 2, 0x302643)
            }
        }
        if self.cover.depth <= 42 {
            self.oval(380, 196, 13, 7, 0x52577b);
            self.oval(379, 193, 11, 6, 0x929799);
            self.oval(376, 190, 6, 2, 0xc0c8bc)
        }
        for (x, y) in FENCES {
            self.rect(x, y - 6, 34, 4, 0x854939);
            for j in 0..5 {
                self.rect(x + j * 8, y - 10, 4, 12, 0x5f3842);
                self.rect(x + j * 8, y - 9, 3, 10, 0xbf784d);
                self.rect(
                    x + j * 8,
                    y - 11,
                    4,
                    3,
                    mix(0xe9ab69, 0xffffff, self.cover.at(x + j * 8, y - 11).snow),
                );
            }
        }
        let dx = -phase.cos() * 3.;
        let rise = 1. + sun * 4.;
        if rays && sun > 0. {
            for y in 0..H {
                for x in 0..W {
                    if !self.clear(x, y, dx, -1.8, rise, (54. / rise) as i32) {
                        let p = &mut self.pixels[(y * W + x) as usize];
                        *p = mix(*p, 0x303068, day * 0.38)
                    }
                }
            }
        }
        for i in 0..self.trees.len() {
            let (x, y, h) = self.trees[i];
            self.tree(x, y, h, s)
        }
        for (i, (x, y)) in HOMES.into_iter().enumerate() {
            self.home(x, y, t, i)
        }
        for (x, y) in LAMPS {
            self.oval(x, y, 8, 3, 0x605269);
            self.rect(x - 3, y - 13, 6, 14, 0x5c3542);
            self.rect(x - 6, y - 14, 12, 4, 0x302643)
        }
        let night = 0.62 * (1. - day)
            + if storm {
                0.21
            } else if wet {
                0.11
            } else {
                0.
            };
        for c in &mut self.pixels {
            *c = mix(mix(*c, 0xff8d50, dusk * 0.22), 0x101746, night)
        }
        for (x, y) in HOMES {
            for a in [-18, 18] {
                self.rect(x + a - 5, y - 19, 10, 11, 0xffba3a);
                self.rect(x + a - 4, y - 18, 8, 7, 0xfff0a0);
                self.rect(x + a - 1, y - 19, 2, 11, 0x8d4133);
                self.rect(x + a - 5, y - 15, 10, 2, 0x8d4133);
                self.glow(x + a, y - 14, 32, 0xff9b26, 0.54 + night * 0.38)
            }
        }
        for (i, (a, b)) in LAMPS.into_iter().chain([(lx, py)]).enumerate() {
            let on = i == 3 || self.lit & (1 << i) != 0;
            if on {
                for y in (b - 58).max(0)..(b + 59).min(H) {
                    for x in (a - 58).max(0)..(a + 59).min(W) {
                        let d = (dist(x - a, y - b) as f32).sqrt();
                        if d >= 58. {
                            continue;
                        }
                        let n = (d / 3.).max(1.);
                        if !rays
                            || self.clear(
                                x,
                                y,
                                (a - x) as f32 / n,
                                (b - y) as f32 / n,
                                17. / n,
                                n as i32,
                            )
                        {
                            let p = &mut self.pixels[(y * W + x) as usize];
                            *p = mix(*p, 0xffaa28, (1. - d / 58.).powi(2) * 0.9)
                        }
                    }
                }
            }
            if i < 3 {
                let v = b - 20 + (wave(t * 3. + i as f32) * 2.) as i32;
                let c = if on { 0xff9922 } else { 0x18eaff };
                self.glow(a, v, 26, c, 0.94);
                for j in -6i32..=6 {
                    let w = 4 - j.abs() * 2 / 3;
                    self.rect(a - w, v + j, w * 2 + 1, 1, c)
                }
                self.rect(a - 1, v - 3, 3, 7, 0xffffff);
                self.rect(a - 3, v, 7, 1, 0xffffff);
            }
        }
        self.oval(px, py, 10, 3, 0x483650);
        let stride = if moving {
            (wave(t * 16.) * 3.) as i32
        } else {
            0
        };
        let y = py - stride.abs() / 2;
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

        if weather == 4 {
            for y in 0..H {
                for x in 0..W {
                    let p = &mut self.pixels[(y * W + x) as usize];
                    *p = mix(
                        *p,
                        0xc8dafa,
                        0.32 + 0.18 * wave(x as f32 * 0.024 + y as f32 * 0.087 + t),
                    )
                }
            }
        }
        for i in 0..self.cover.air.len() {
            let f = self.cover.air[i];
            let (x, y) = f.position();
            if f.tint == 0 {
                let size = 1 + f.x % 2;
                self.rect(x, y, size, size, 0xffffff)
            } else {
                self.rect(x - 1, y, 4, 2, f.tint);
                self.rect(x + 1, y - 1, 2, 1, 0xffda86)
            }
        }
        if storm && t % 7. < 0.21 {
            for c in &mut self.pixels {
                *c = mix(*c, 0xceeaff, 0.35 * (1. - t % 7. / 0.21))
            }
        }
        for i in 0..if storm {
            980
        } else if wet {
            540
        } else if snow {
            0
        } else {
            38
        } {
            let v = hash(i, 55) % 55;
            let mut x = hash(i, 36);
            let mut y = hash(i, 38);
            if wet {
                y = (y + (t * (v + 260) as f32) as i32) % H;
                x = (x + 960 - (t * if storm { 138. } else { 27. }) as i32
                    + (wave(t + i as f32) * 7.) as i32)
                    .rem_euclid(W);
                {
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
    dx: f32,
    dy: f32,
    season: u32,
) -> *const Color {
    GAME.with_borrow_mut(|g| {
        g.step(dt, dx, dy);
        let s = match season {
            1 => Season::Spring,
            2 => Season::Summer,
            3 => Season::Autumn,
            _ => Season::Winter,
        };
        g.cover.advance(dt, s, weather, hour);
        g.draw(t, hour, weather, rays, dx != 0. || dy != 0., s);
        g.pixels.as_ptr()
    })
}
#[no_mangle]
pub extern "C" fn cover_state() -> u32 {
    GAME.with_borrow(|g| g.cover.depth | (g.cover.leaves << 8))
}
#[no_mangle]
pub extern "C" fn state() -> u32 {
    GAME.with_borrow(|g| g.lit << 18 | (g.y as u32) << 9 | g.x as u32)
}
#[no_mangle]
pub extern "C" fn reset() {
    GAME.with_borrow_mut(|g| *g = Scene::new())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn village_route() {
        let mut g = Scene::new();
        for (x, y) in [
            (103, 143),
            (103, 112),
            (103, 143),
            (176, 143),
            (176, 202),
            (176, 143),
            (398, 143),
            (398, 112),
        ] {
            for _ in 0..120 {
                let dx = x as f32 - g.x;
                let dy = y as f32 - g.y;
                if dx.abs() + dy.abs() < 2. {
                    break;
                }
                g.step(0.04, dx, dy)
            }
            assert!(dist(g.x as i32 - x, g.y as i32 - y) < 9)
        }
        assert_eq!(g.lit, 7);
        assert!(!g.open(river(95), 95));
        assert!(g.open(river(143), 143));
        assert!(!g.open(103, 75))
    }
    #[test]
    fn ray_height_controls_visibility() {
        let g = Scene::new();
        assert!(!g.clear(103, 102, 0., -3., 1., 10));
        assert!(g.clear(103, 102, 0., -3., 8., 10))
    }
    #[test]
    fn seasons_and_rays_change_the_render() {
        let mut g = Scene::new();
        let mut samples = vec![];
        for s in [
            Season::Winter,
            Season::Spring,
            Season::Summer,
            Season::Autumn,
        ] {
            g.draw(1., 14., 0, true, false, s);
            samples.push(g.pixels[142 * 480 + 150]);
            let traced = g.pixels.clone();
            g.draw(1., 14., 0, false, false, s);
            assert_ne!(traced, g.pixels);
        }
        samples.sort();
        samples.dedup();
        assert_eq!(samples.len(), 4)
    }
}
