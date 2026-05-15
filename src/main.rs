use crate::walks::{AreaWalk, WalkSelection};
use egui_extras::{Column, TableBuilder};
use egui_inspect::{
    DEFAULT_FRAME_STYLE, EframeMain, EguiInspect,
    egui::{
        Color32, ColorImage, ScrollArea, Stroke, Style, TextureHandle, TextureOptions, Vec2b,
        Window, vec2,
    },
    egui_plot::{GridMark, Line, Plot, PlotImage, PlotPoint, Polygon, Text},
    logging::{FileLogOption, log::info, setup_mixed_logger},
};
use egui_inspect_wrap::VisualsUi;
use std::ops::RangeInclusive;

mod walks;

#[derive(Clone, PartialEq)]
struct BoolTable {
    inner: Vec<Vec<bool>>,
    disable_center: bool,
}

impl BoolTable {
    fn new(n: usize, disable_center: bool) -> Self {
        Self {
            inner: (0..n).map(|_| vec![false; n]).collect(),
            disable_center,
        }
    }
}

impl EguiInspect for BoolTable {
    fn inspect_mut(&mut self, label: &str, ui: &mut egui_inspect::egui::Ui) {
        match self.disable_center {
            true => ui.label("contests ❓").on_hover_text("Which squares in its neighbourhood this kind of piece will contest."),
            false => {
                ui.label("threat matrix❓").on_hover_text("Setting col j of row i indicates that faction i respects the contestations of faction j.")
            }
        };
        let n = self.inner.len();
        let m = n / 2;
        TableBuilder::new(ui)
            .columns(Column::auto(), n)
            .id_salt(label)
            .body(|body| {
                body.rows(0.0, n, |mut row| {
                    for j in 0..n {
                        let i = row.index();
                        row.col(|ui| {
                            if i == m && j == m && self.disable_center {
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

#[derive(Clone)]
struct Faction {
    color: Color32,
    contests: BoolTable,
    last: usize,
}

impl PartialEq for Faction {
    fn eq(&self, other: &Self) -> bool {
        self.contests == other.contests
    }
}

impl EguiInspect for Faction {
    fn inspect_mut(&mut self, label: &str, ui: &mut egui_inspect::egui::Ui) {
        DEFAULT_FRAME_STYLE.to_frame().show(ui, |ui| {
            ui.strong(label);
            self.color.inspect_mut("color", ui);
            self.contests.inspect_mut(label, ui);
        });
    }
}

impl Default for Faction {
    fn default() -> Self {
        Self {
            color: Color32::BLUE.additive(),
            contests: BoolTable {
                // NOTE: a chess knight pattern
                inner: vec![
                    vec![false, true, false, true, false],
                    vec![true, false, false, false, true],
                    vec![false, false, true, false, false],
                    vec![true, false, false, false, true],
                    vec![false, true, false, true, false],
                ],
                disable_center: true,
            },
            last: 0,
        }
    }
}

impl Faction {
    fn contests_around(&self, i: usize, j: usize) -> Vec<(usize, usize)> {
        let mut v = vec![];
        let n = self.contests.inner.len();
        let m = self.contests.inner.len() / 2;
        let f = |k: usize, o: usize| (k + o).checked_sub(m);
        for p in 0..n {
            for q in 0..n {
                if self.contests.inner[p][q]
                    && let (Some(ni), Some(nj)) = (f(i, p), f(j, q))
                {
                    v.push((ni, nj))
                }
            }
        }
        v
    }
}

#[derive(EguiInspect, Clone, PartialEq)]
struct Factions {
    #[inspect(name = "factions")]
    inner: Vec<Faction>,
    #[inspect(name = "threat matrix")]
    threat_mat: BoolTable,
}

/// our "playfield", encapsulates data that would need to be reset between radius, or walk pattern changes
struct Board {
    /// holds contestation flags for up to 8 factions, for each cell in some grid
    contestation: Vec<Vec<u8>>,
    /// faction id of piece holding this cell (255 if none)
    held: Vec<Vec<u8>>,
    walk: AreaWalk,
    tex: Option<TextureHandle>,
    filled: bool,
}

impl Board {
    fn new(ws: WalkSelection) -> Self {
        info!("Generating new board: {ws:?}");
        let walk: AreaWalk = ws.into();
        Self {
            contestation: (0..walk.sidelen).map(|_| vec![0; walk.sidelen]).collect(),
            held: (0..walk.sidelen).map(|_| vec![255; walk.sidelen]).collect(),
            walk,
            tex: None,
            filled: false,
        }
    }
    fn sidelen(&self) -> usize {
        self.walk.sidelen
    }
    fn sim_reset(&mut self) {
        self.filled = false;
        for i in 0..self.sidelen() {
            self.contestation[i].fill(0);
            self.held[i].fill(255);
        }
    }
    fn update_tex(&mut self, cmap: &[Color32], ui: &mut egui_inspect::egui::Ui) {
        let w = self.sidelen();
        let mut rgb = vec![0; w * w * 3];
        for i in 0..w {
            for j in 0..w {
                let fac = self.held[i][j] as usize;
                let pcol = cmap[fac];
                for k in 0..3 {
                    rgb[3 * w * (w - 1 - j) + 3 * i + k] = pcol[k];
                }
            }
        }
        let cimage = ColorImage::from_rgb([w, w], &rgb);
        self.tex = Some(
            ui.ctx()
                .load_texture("board", cimage, TextureOptions::NEAREST),
        );
    }
}

#[derive(EguiInspect, Default)]
#[inspect(no_border)]
struct BasicOpts {
    #[inspect(name = "show curve")]
    show_curve: bool,
    #[inspect(name = "show (some) sequence numbers")]
    show_seqnum: bool,
    #[inspect(name = "show (some) contestation outlines")]
    contestation_outlines: bool,
    #[inspect(name = "edit app style")]
    edit_style: bool,
}

#[derive(EguiInspect)]
struct ContinuousUpdate {
    #[inspect(name = "updates per frame", min = 1.0)]
    rate: usize,
    enabled: bool,
}

#[derive(EframeMain)]
struct KnightSpirals {
    board: Board,
    factions: Factions,
    next_fac: usize,
    walk_kind: WalkSelection,
    n_steps: usize,
    visuals: VisualsUi,
    opts: BasicOpts,
    co: ContinuousUpdate,
    cmap: Vec<Color32>,
}

impl Default for KnightSpirals {
    fn default() -> Self {
        setup_mixed_logger(FileLogOption::NoFileLog);
        let mut factions = Factions {
            inner: vec![Default::default(), Default::default()],
            threat_mat: BoolTable::new(2, false),
        };
        factions.inner[1].color = Color32::RED.additive();
        factions.threat_mat.inner[0][1] = true;
        factions.threat_mat.inner[1][0] = true;
        let walk_kind = WalkSelection::Spiral { radius: 300 };
        Self {
            walk_kind,
            board: Board::new(walk_kind),
            factions,
            next_fac: 0,
            visuals: Default::default(),
            opts: Default::default(),
            n_steps: 100_000,
            co: ContinuousUpdate {
                rate: 10_000,
                enabled: false,
            },
            cmap: vec![Color32::LIGHT_GRAY; 256],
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

impl KnightSpirals {
    fn contesting_factions(&self, i: usize, j: usize) -> Vec<usize> {
        let mut v = vec![];
        for k in 0..8 {
            if (1 << k) & self.board.contestation[i][j] > 0 {
                v.push(k);
            }
        }
        v
    }
    fn contest(&mut self, i: usize, j: usize, k: usize) {
        self.board.contestation[i][j] |= 1 << k;
    }
    fn step(&mut self) {
        let respects = &self.factions.threat_mat.inner[self.next_fac];
        // find next uncontested cell for this faction
        let (mut i, mut j) = (0, 0);
        let mut next = self.factions.inner[self.next_fac].last;
        loop {
            if next >= self.board.walk.indices.len() {
                self.board.filled = true;
                return;
            }
            [i, j] = self.board.walk.indices[next];
            let cf = self.contesting_factions(i, j);
            next += 1;
            if self.board.held[i][j] == 255 && !cf.iter().any(|i| respects[*i]) {
                break; // NOTE: we can put a piece in this cell
            }
        }
        self.factions.inner[self.next_fac].last = next;

        self.board.held[i][j] = self.next_fac as u8;
        self.contest(i, j, self.next_fac);
        for (ni, nj) in self.factions.inner[self.next_fac].contests_around(i, j) {
            if ni < self.board.sidelen() && nj < self.board.sidelen() {
                self.contest(ni, nj, self.next_fac);
            }
        }

        self.next_fac += 1;
        self.next_fac %= self.factions.inner.len();
    }
    fn get_color(&self, i: usize) -> Color32 {
        if i < self.factions.inner.len() {
            self.factions.inner[i].color
        } else {
            Color32::from_rgb_additive(50, 50, 50)
        }
    }
    fn contest_color(&self, i: usize, j: usize) -> Color32 {
        let cfs = self.contesting_factions(i, j);
        if cfs.is_empty() {
            return self.get_color(255);
        };
        let q = cfs.len() as u8;
        let (mut tr, mut tg, mut tb) = (0, 0, 0);
        for k in cfs {
            let [r, g, b, _] = self.get_color(k).to_array();
            tr += r / q;
            tg += g / q;
            tb += b / q;
        }
        Color32::from_rgb(tr, tg, tb)
    }
    fn sim_reset(&mut self) {
        self.next_fac = 0;
        for fac in &mut self.factions.inner {
            fac.last = 0;
        }
    }
}

const HELP_STR: &str = "Use ctrl + scroll whell to zoom within the plot.

Annotations like sequence numbers and contestation outlines are limited to the first 1000 or so cells.

\"Push default\" (in the factions drop-down) adds another faction.";

impl EguiInspect for KnightSpirals {
    fn inspect_mut(&mut self, _label: &str, ui: &mut egui_inspect::egui::Ui) {
        Window::new("Settings").show(ui.ctx(), |ui| {
            ScrollArea::vertical().show(ui, |ui| {
                ui.label("Note, question marks like this will show help text on hover. ❓")
                    .on_hover_text(HELP_STR);

                let old_wk = self.walk_kind;
                self.walk_kind.inspect_mut("walk kind", ui);
                if old_wk != self.walk_kind {
                    self.board = Board::new(self.walk_kind);
                    self.sim_reset();
                }

                self.opts.inspect_mut("", ui);

                if ui.button("single step").clicked() {
                    self.step();
                    self.board.update_tex(&self.cmap, ui);
                }
                ui.horizontal(|ui| {
                    if ui.button("n steps").clicked() {
                        for _ in 0..self.n_steps {
                            self.step();
                        }
                        self.board.update_tex(&self.cmap, ui);
                    }
                    self.n_steps.inspect_mut("n", ui);
                });

                self.co.inspect_mut("continuous updates", ui);
                if self.co.enabled && !self.board.filled {
                    for _ in 0..self.co.rate {
                        self.step();
                    }
                    self.board.update_tex(&self.cmap, ui);
                    ui.ctx().request_repaint();
                }

                let reset_clicked = ui.button("reset").clicked();
                let old_factions = self.factions.clone();
                self.factions.inspect_mut("", ui);
                if self.factions.inner.len() > 8 {
                    self.factions.inner.pop();
                }
                if reset_clicked || old_factions != self.factions {
                    self.board.sim_reset();
                    self.sim_reset();
                    self.board.update_tex(&self.cmap, ui);
                }
                if self.factions.inner.len() != self.factions.threat_mat.inner.len() {
                    self.factions.threat_mat = BoolTable::new(self.factions.inner.len(), false);
                }
            });
        });

        let old_cmap = std::mem::take(&mut self.cmap);
        self.cmap = (0..256).map(|k| self.get_color(k)).collect(); // TODO: too wasteful?
        if self.board.tex.is_none() || old_cmap != self.cmap {
            self.board.update_tex(&self.cmap, ui);
        }

        if self.opts.edit_style {
            Window::new("style").show(ui.ctx(), |ui| {
                ScrollArea::vertical().show(ui, |ui| {
                    self.visuals.inspect_mut("egui style", ui);

                    // TODO: should ideally only set when changing
                    ui.ctx().set_style(Style {
                        visuals: self.visuals.clone().into(),
                        ..Default::default()
                    })
                });
            });
        }

        Plot::new("plot")
            .x_axis_formatter(int_fmtr)
            .y_axis_formatter(int_fmtr)
            .show_grid(Vec2b::FALSE)
            .data_aspect(1.0)
            .show(ui, |pui| {
                let wf = self.board.sidelen() as f32;
                pui.image(PlotImage::new(
                    "board",
                    self.board.tex.as_ref().unwrap(),
                    PlotPoint::new(0, 0),
                    vec2(wf, wf),
                ));
                if self.opts.contestation_outlines {
                    for (n, [x, y]) in self.board.walk.centered_float.iter().take(1000).enumerate()
                    {
                        let [i, j] = self.board.walk.indices[n];
                        if self.board.contestation[i][j] > 0 {
                            pui.polygon(
                                Polygon::new(
                                    "",
                                    vec![
                                        [x - 0.45, y - 0.45],
                                        [x - 0.45, y + 0.45],
                                        [x + 0.45, y + 0.45],
                                        [x + 0.45, y - 0.45],
                                    ],
                                )
                                .stroke(Stroke::new(4.0, self.contest_color(i, j)))
                                .fill_color(Color32::from_rgba_unmultiplied(0, 0, 0, 0)),
                            );
                        }
                    }
                }
                if self.opts.show_seqnum {
                    for (n, [x, y]) in self.board.walk.centered_float.iter().take(1000).enumerate()
                    {
                        let nl = format!("{n}");
                        // TODO: should autohide at small scales
                        pui.text(Text::new(&nl, PlotPoint::new(*x, *y), &nl));
                    }
                }
                if self.opts.show_curve {
                    // TODO: show only portion?
                    pui.line(Line::new("", self.board.walk.centered_float.clone()));
                }
            });
    }
}
