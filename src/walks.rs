use egui_inspect::EguiInspect;

#[allow(dead_code)]
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
enum Dir {
    Up = 0,
    Left = 1,
    Down = 2,
    Right = 3,
}

impl Dir {
    fn cycle(&mut self) {
        let as_u8 = unsafe { (self as *mut Self as *mut u8).as_mut().unwrap() };
        *as_u8 += 1;
        *as_u8 %= 4;
    }
}

struct SpiralWalk {
    /// current square width
    w: u64,
    /// step along current walk of square side
    i: u64,
    d: Dir,
    x: i64,
    y: i64,
}

impl SpiralWalk {
    fn new() -> Self {
        Self {
            w: 1,
            i: 0,
            d: Dir::Right,
            x: 0,
            y: 0,
        }
    }
}

impl Iterator for SpiralWalk {
    type Item = (i64, i64);

    fn next(&mut self) -> Option<Self::Item> {
        let prev = (self.x, self.y);

        let max_steps = match self.d {
            Dir::Up => self.w - 2,
            Dir::Right => self.w,
            _ => self.w - 1,
        };

        if self.i == max_steps {
            self.d.cycle();
            self.i = 0;
            if self.d == Dir::Up {
                self.w += 2;
            }
        };

        match self.d {
            Dir::Up => self.y += 1,
            Dir::Left => self.x -= 1,
            Dir::Down => self.y -= 1,
            Dir::Right => self.x += 1,
        }
        self.i += 1;

        Some(prev)
    }
}

pub struct AreaWalk {
    pub indices: Vec<[usize; 2]>,
    pub centered_float: Vec<[f64; 2]>,
    pub sidelen: usize,
}

struct HilbertCurve {
    radius: usize,
    points: Vec<[i64; 2]>,
}

impl Default for HilbertCurve {
    fn default() -> Self {
        Self {
            radius: 1,
            points: vec![[-1, -1], [-1, 1], [1, 1], [1, -1]],
        }
    }
}

impl HilbertCurve {
    fn iterate(&mut self) {
        let mut new_points = Vec::with_capacity(4 * self.points.len());
        let r = 2 * self.radius as i64;
        for [x, y] in &self.points {
            new_points.push([*y - r, *x - r]);
        }
        for [x, y] in &self.points {
            new_points.push([*x - r, *y + r]);
        }
        for [x, y] in &self.points {
            new_points.push([*x + r, *y + r]);
        }
        for [x, y] in &self.points {
            new_points.push([-*y + r, -*x - r]);
        }
        self.points = new_points;
        self.radius *= 2;
    }
}

#[derive(Clone, Copy, EguiInspect, PartialEq, Debug)]
pub enum WalkSelection {
    Spiral {
        #[inspect(min = 1.0, max = 2000.0)]
        radius: usize,
    },
    Hilbert {
        #[inspect(min = 1.0, max = 12.0)]
        iterations: usize,
    },
}

impl From<WalkSelection> for AreaWalk {
    fn from(value: WalkSelection) -> Self {
        match value {
            WalkSelection::Spiral { radius } => {
                let sidelen = 2 * radius + 1;
                let mut indices = Vec::with_capacity(sidelen * sidelen);
                let mut centered_float = Vec::with_capacity(sidelen * sidelen);
                for p in SpiralWalk::new() {
                    let mw = radius as i64;
                    if p.0.abs() > mw || p.1 > mw {
                        break;
                    }
                    indices.push([(p.0 + mw) as usize, (p.1 + mw) as usize]);
                    centered_float.push([p.0 as f64, p.1 as f64]);
                }
                AreaWalk {
                    indices,
                    centered_float,
                    sidelen,
                }
            }
            WalkSelection::Hilbert { iterations: iters } => {
                let mut hc = HilbertCurve::default();
                for _ in 0..iters {
                    hc.iterate();
                }
                let rf = hc.radius as f64 - 0.5;
                let ri = hc.radius as i64;
                let f = |z| ((z - 1) / 2 + ri) as usize;
                let mut indices = Vec::with_capacity(hc.points.len());
                let mut centered_float = Vec::with_capacity(hc.points.len());
                for [x, y] in &hc.points {
                    let [i, j] = [f(*x), f(*y)];
                    indices.push([i, j]);
                    centered_float.push([i as f64 - rf, j as f64 - rf]);
                }
                AreaWalk {
                    indices,
                    centered_float,
                    sidelen: 2 * hc.radius,
                }
            }
        }
    }
}
