use egui_extras::TableBuilder;
use egui_inspect::{
    EframeMain, EguiInspect,
    egui::{Color32, Stroke, Vec2b, Window},
    egui_plot::{GridMark, Line, Plot, PlotPoint, Polygon, Text},
};
use std::ops::RangeInclusive;

struct BoolTable {
    inner: Vec<Vec<bool>>,
}

impl EguiInspect for BoolTable {
    fn inspect_mut(&mut self, _label: &str, ui: &mut egui_inspect::egui::Ui) {
        let n = self.inner.len();
        let m = n / 2;
        TableBuilder::new(ui).body(|body| {
            body.rows(0.0, n, |mut row| {
                for j in 0..n {
                    let i = row.index();
                    row.col(|ui| {
                        if i == m && j == m {
                            true.inspect("", ui);
                        } else {
                            self.inner[i][j].inspect_mut("", ui);
                        }
                    });
                }
            })
        });
    }
}

#[derive(EguiInspect)]
struct Faction {
    color: Color32,
    threatens: BoolTable,
}

impl Default for Faction {
    fn default() -> Self {
        Self {
            color: Color32::BLUE.additive(),
            threatens: BoolTable {
                inner: vec![
                    vec![false, true, false, true, false],
                    vec![true, false, false, false, true],
                    vec![false, false, true, false, false],
                    vec![true, false, false, false, true],
                    vec![false, true, false, true, false],
                ],
            },
        }
    }
}

#[derive(EguiInspect)]
struct Factions {
    #[inspect(name = "factions")]
    inner: Vec<Faction>,
}

#[derive(EframeMain)]
struct KnightSpirals {
    /// holds contestation flags for up to 8 factions, for each cell in some grid
    contestation: Vec<Vec<u8>>,
    /// faction id of piece holding this cell (0 if none)
    held: Vec<Vec<u8>>,
    walk: Vec<[f64; 2]>,
    show_seqnum: bool,
    show_curve: bool,
    factions: Factions,
}

const MAX_SIDELEN: usize = 101;

impl Default for KnightSpirals {
    fn default() -> Self {
        let mut walk = vec![];
        for p in SpiralWalk::new() {
            let mw = (MAX_SIDELEN / 2) as i64;
            if p.0.abs() >= mw || p.1 >= mw {
                break;
            }
            walk.push([p.0 as f64, p.1 as f64]);
        }
        Self {
            contestation: (0..MAX_SIDELEN).map(|_| vec![0; MAX_SIDELEN]).collect(),
            held: (0..MAX_SIDELEN).map(|_| vec![0; MAX_SIDELEN]).collect(),
            show_seqnum: true,
            show_curve: false,
            walk,
            factions: Factions {
                inner: vec![Default::default()],
            },
        }
    }
}

fn int_fmtr(gm: GridMark, _: &RangeInclusive<f64>) -> String {
    let rounded = gm.value.round();
    match (gm.value - rounded).abs() < 1e-9 {
        true => format!("{}", rounded as i32),
        false => String::new(),
    }
}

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

impl KnightSpirals {
    fn step(&mut self) {
        self.held[MAX_SIDELEN / 2][MAX_SIDELEN / 2] = 1;
        self.held[1 + MAX_SIDELEN / 2][MAX_SIDELEN / 2] = 2;
    }
    fn get_color(&self, i: usize) -> Color32 {
        if i > 0 && i <= self.factions.inner.len() {
            self.factions.inner[i - 1].color
        } else {
            Color32::LIGHT_GRAY
        }
    }
}

impl EguiInspect for KnightSpirals {
    fn inspect_mut(&mut self, _label: &str, ui: &mut egui_inspect::egui::Ui) {
        Window::new("Settings").show(ui.ctx(), |ui| {
            self.show_seqnum.inspect_mut("show sequence numbers", ui);
            self.show_curve.inspect_mut("show curve", ui);
            if ui.button("step 1x").clicked() {
                self.step();
            }
            self.factions.inspect_mut("", ui);
        });
        Plot::new("plot")
            .x_axis_formatter(int_fmtr)
            .y_axis_formatter(int_fmtr)
            .show_grid(Vec2b::FALSE)
            .data_aspect(1.0)
            .show(ui, |pui| {
                for (n, [x, y]) in self.walk.iter().enumerate() {
                    let nl = format!("{n}");
                    // TODO: should autohide at small scales
                    if self.show_seqnum {
                        pui.text(Text::new(&nl, PlotPoint::new(*x, *y), &nl));
                    }
                }
                if self.show_curve {
                    pui.line(Line::new("", self.walk.clone()));
                }
                let mw = (MAX_SIDELEN / 2) as f64;
                for i in 0..MAX_SIDELEN {
                    for j in 0..MAX_SIDELEN {
                        let (fx, fy) = (i as f64 - mw, j as f64 - mw);
                        pui.polygon(
                            Polygon::new(
                                "",
                                vec![
                                    [fx - 0.45, fy - 0.45],
                                    [fx - 0.45, fy + 0.45],
                                    [fx + 0.45, fy + 0.45],
                                    [fx + 0.45, fy - 0.45],
                                ],
                            )
                            .stroke(Stroke::new(0.0, self.get_color(self.held[i][j] as usize))),
                        );
                    }
                }
            });
    }
}
