use eframe::egui;
use egui::Vec2b;
use egui_plot::{Line, Plot, PlotBounds, PlotPoints};

mod farquhar_collatz;
use farquhar_collatz::FarquharParams;

#[derive(Clone, Copy, PartialEq)]
enum ModelChoice {
    Rectangular,
    Farquhar
}

struct PhotoApp {
    alpha: f64,
    a_max: f64,
    auto_bounds: bool,
    x_min: f64,
    x_max: f64,
    y_min: f64,
    y_max: f64,
    model: ModelChoice,
    farquhar: FarquharParams,
}

impl Default for PhotoApp {
    fn default() -> Self {
        Self {
            alpha: 0.02,
            a_max: 20.0,
            auto_bounds: true,
            x_min: 0.0,
            x_max: 300.0,
            y_min: 0.0,
            y_max: 25.0,
            model: ModelChoice::Rectangular,
            farquhar: FarquharParams::default(),
        }
    }
}

impl eframe::App for PhotoApp {
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("Photosynthesis Model");

            egui::ComboBox::from_label("Model")
                .selected_text(match self.model {
                    ModelChoice::Rectangular => "Rectangular",
                    ModelChoice::Farquhar => "Farquhar",
                })
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut self.model, ModelChoice::Rectangular, "Rectangular");
                    ui.selectable_value(&mut self.model, ModelChoice::Farquhar, "Faquhar");
                });

            if self.model == ModelChoice::Rectangular {
                ui.collapsing("Rectangular params", |ui| {
                    ui.add(egui::Slider::new(&mut self.alpha, 0.001..=0.05)
                        .text("Quantum efficiency (α)"));

                    ui.add(egui::Slider::new(&mut self.a_max, 5.0..=50.0)
                        .text("Max assimilation (Amax)"));
                });
            }

            if self.model == ModelChoice::Farquhar {
                ui.collapsing("Farquhar params", |ui| {
                    ui.add(egui::DragValue::new(&mut self.farquhar.co2).speed(1.0).prefix("CO2: "));
                    ui.add(egui::DragValue::new(&mut self.farquhar.par).speed(10000).prefix("Par: "));
                    ui.add(egui::Slider::new(&mut self.farquhar.fpar, 0.0..=1.0).text("Fpar: "));
                    ui.add(egui::Slider::new(&mut self.farquhar.alphaa, 0.0..=1.0).text("Alphaa: "));

                    ui.separator();

                    // pstair group (two rows to save space)
                    ui.horizontal(|ui| {
                        ui.add(egui::DragValue::new(&mut self.farquhar.pstair_min).speed(0.1).prefix("pstair_min: "));
                        ui.add(egui::DragValue::new(&mut self.farquhar.pstair_low).speed(0.1).prefix("pstair_low: "));
                    });
                    ui.horizontal(|ui| {
                        ui.add(egui::DragValue::new(&mut self.farquhar.pstair_high).speed(0.1).prefix("pstair_high: "));
                        ui.add(egui::DragValue::new(&mut self.farquhar.pstair_max).speed(0.1).prefix("pstair_max: "));
                    });

                    ui.separator();

                    // lambda and daylength sliders
                    ui.add(egui::Slider::new(&mut self.farquhar.lambda, 0.1..=0.99).text("lambda"));
                    ui.add(egui::Slider::new(&mut self.farquhar.daylength, 1.0..=24.0).text("daylength"));
                });
            }
            
   
            // Allow user to choose automatic bounds (computed from the curve) or set them manually
            ui.checkbox(&mut self.auto_bounds, "Auto bounds");
            if !self.auto_bounds {
                let (_x_min_response, x_max_response) = ui.horizontal(|ui| {
                    ui.label("X min:");
                    let x_min_response = ui.add(
                        egui::DragValue::new(&mut self.x_min)
                            .speed(0.1)
                            .clamp_range(0.0..=f64::INFINITY),
                    );
                    ui.label("X max:");
                    let x_max_response = ui.add(
                        egui::DragValue::new(&mut self.x_max)
                            .speed(0.1)
                            .clamp_range(0.0..=f64::INFINITY),
                    );
                    (x_min_response, x_max_response)
                }).inner;

                let (_y_min_response, y_max_response) = ui.horizontal(|ui| {
                    ui.label("Y min:");
                    let y_min_response = ui.add(
                        egui::DragValue::new(&mut self.y_min)
                            .speed(0.1)
                            .clamp_range(0.0..=f64::INFINITY),
                    );
                    ui.label("Y max:");
                    let y_max_response = ui.add(
                        egui::DragValue::new(&mut self.y_max)
                            .speed(0.1)
                            .clamp_range(0.0..=f64::INFINITY),
                    );
                    (y_min_response, y_max_response)
                }).inner;

                // Validate and show errors (do not mutate the user's inputs)
                let invalid_x = self.x_max <= self.x_min;
                let invalid_y = self.y_max <= self.y_min;
                if invalid_x {
                    // highlight the offending control (x_max)
                    ui.painter().rect_stroke(
                        x_max_response.rect, 
                        egui::Rounding::same(2.0),
                        egui::Stroke::new(2.0, egui::Color32::RED),
                    );
                    ui.colored_label(egui::Color32::RED, "x_max must be greater than x_min");
                }
                if invalid_y {
                    // highlight the offending control (y_max)
                    ui.painter().rect_stroke(
                        y_max_response.rect, 
                        egui::Rounding::same(2.0),
                        egui::Stroke::new(2.0, egui::Color32::RED),
                    );
                    ui.colored_label(egui::Color32::RED, "y_max must be greater than y_min");
                }
            }

            // Use local sanitized bounds for sampling/plotting so the app doesn't panic
            let mut plot_x_min = self.x_min;
            let mut plot_x_max = self.x_max;
            let mut plot_y_min = self.y_min;
            let mut plot_y_max = self.y_max;

            // if the user's manual bounds are invalid, use the app defaults instead
            let defaults = Self::default();
            if plot_x_max <= plot_x_min || plot_x_max <= 0.0 {
                plot_x_min = defaults.x_min;
                plot_x_max = defaults.x_max;
            }
            if plot_y_max <= plot_y_min || plot_y_max <= 0.0 {
                plot_y_min = defaults.y_min;
                plot_y_max = defaults.y_max;
            }


            let px_per_sample = 10.0;
            let plot_px = ui.available_width().max(1.0);
            let samples = ((plot_px / px_per_sample).round() as usize).max(2);
            let dx = (plot_x_max - plot_x_min) / (samples as f64 - 1.0);

            Plot::new("photosynthesis_plot")
                .auto_bounds(Vec2b::new(self.auto_bounds, self.auto_bounds))
                .x_axis_label("Light intensity")
                .y_axis_label("Photosynthetic rate")
                .show(ui, |plot_ui| {
                    let points = self.compute_curve(plot_x_min, plot_x_max, samples);
                    let points = match self.model {
                        ModelChoice::Rectangular => self.compute_curve(plot_x_min, plot_x_max, samples),
                        ModelChoice::Farquhar => {
                            farquhar_collatz::compute_curve(plot_x_min, dx, samples, &self.farquhar)
                        }
                    };
                    let plot_points: PlotPoints = points.into();
                    let line =Line::new(plot_points);

                    if !self.auto_bounds{
                        plot_ui.set_plot_bounds(
                            PlotBounds::from_min_max([plot_x_min, plot_y_min], [plot_x_max, plot_y_max])
                        );
                    }
                    plot_ui.line(line);
                });
        });
    }
}

impl PhotoApp {
    fn compute_curve(&self, x_min: f64, x_max: f64, samples: usize) -> Vec<[f64; 2]> {
        let mut pts = Vec::with_capacity(samples);
        
        let dx = (x_max - x_min) / (samples as f64 - 1.0);
        
        for i in 0..samples {
            let light = x_min + i as f64 * dx;
            
            let rate = (self.alpha * light)
                / (1.0 + (self.alpha * light / self.a_max));
            pts.push([light, rate]);
        }

        pts
    }
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions::default();
    eframe::run_native(
        "Interactive Photosynthesis",
        options,
        Box::new(|_| Box::new(PhotoApp::default())),
    )
}