mod libs;

use eframe::egui;
use libs::{widgets, AdwAccent, VisualConfig};

struct DemoApp {
    config: VisualConfig,
    notifications: usize,
    notifications_enabled: bool,
    selected_accent: usize,
}

impl DemoApp {
    fn new(config: VisualConfig) -> Self {
        Self {
            config,
            notifications: 0,
            notifications_enabled: true,
            selected_accent: 0,
        }
    }
}

impl eframe::App for DemoApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        widgets::adw_application_window(ctx, |ui| {
            widgets::adw_header_bar(
                ui,
                "Visual Library Demo",
                Some("Demonstração independente de libs.rs"),
                |_ui| {},
                |ui| {
                    if widgets::gtk_button_suggested(ui, "Alternar tema").clicked() {
                        self.config.toggle_scheme();
                        self.config.apply_to_ctx(ctx);
                    }
                },
            );

            let content_style = ui.style().clone();
            let mut scrollbar_style = (*content_style).clone();
            scrollbar_style.spacing.scroll.foreground_color = true;
            scrollbar_style.spacing.scroll.bar_width = 6.0;
            scrollbar_style.visuals.widgets.inactive.fg_stroke.color =
                self.config.palette.accent_color;
            scrollbar_style.visuals.widgets.hovered.fg_stroke.color =
                self.config.palette.accent_color;
            scrollbar_style.visuals.widgets.active.fg_stroke.color =
                self.config.palette.accent_color;

            ui.scope(|ui| {
                ui.set_style(std::sync::Arc::new(scrollbar_style));
                egui::ScrollArea::vertical().show(ui, |ui| {
                    ui.set_style(content_style.clone());
                    ui.add_space(24.0);
                widgets::adw_clamp(ui, 680.0, |ui| {
                    ui.heading("Biblioteca visual comum");
                    ui.add_space(6.0);
                    ui.label(
                        "Este programa utiliza uma cópia de libs.rs. Não contém código do Arcade-Games, áudio ou lógica de jogo.",
                    );
                    ui.add_space(18.0);

                    widgets::adw_banner(
                        ui,
                        "A biblioteca funciona sem GTK4 nem gtk-rs.",
                        Some("Percebido"),
                    );
                    ui.add_space(18.0);

                    widgets::adw_preferences_group(
                        ui,
                        Some("Preferências"),
                        Some("Exemplo de controlos reutilizáveis"),
                        |ui| {
                            widgets::adw_switch_row(
                                ui,
                                "Notificações",
                                Some("Activar avisos desta aplicação de demonstração"),
                                false,
                                &mut self.notifications_enabled,
                            );
                            widgets::adw_combo_row(
                                ui,
                                "demo-accent",
                                "Cor de destaque",
                                Some("A alteração é aplicada imediatamente"),
                                true,
                                &mut self.selected_accent,
                                &["Azul", "Verde", "Violeta"],
                            );
                        },
                    );

                    let accent = match self.selected_accent {
                        1 => AdwAccent::Green,
                        2 => AdwAccent::Purple,
                        _ => AdwAccent::Blue,
                    };
                    if self.config.accent != accent {
                        self.config = self.config.clone().with_accent(accent);
                        self.config.apply_to_ctx(ctx);
                    }

                    ui.add_space(18.0);
                    widgets::adw_preferences_group(
                        ui,
                        Some("Acções"),
                        Some("Botões e estado da aplicação"),
                        |ui| {
                            widgets::adw_action_row(
                                ui,
                                "Contador de demonstração",
                                Some("Exemplo de uma acção independente"),
                                true,
                                |ui| {
                                    if widgets::gtk_button_suggested(ui, "Incrementar").clicked() {
                                        self.notifications += 1;
                                    }
                                },
                            );
                        },
                    );

                    ui.add_space(12.0);
                    ui.horizontal(|ui| {
                        ui.label(format!("Acções executadas: {}", self.notifications));
                        if widgets::gtk_button_flat(ui, "Repor").clicked() {
                            self.notifications = 0;
                        }
                    });

                    ui.add_space(18.0);
                    widgets::adw_status_page(
                        ui,
                        "✓",
                        "Demonstração pronta",
                        "Os componentes acima são fornecidos por src/libs.rs.",
                        None,
                    );
                    ui.add_space(24.0);
                    ui.label(
                        egui::RichText::new("Backend: egui / eframe 0.31")
                            .small()
                            .color(ui.visuals().weak_text_color()),
                    );
                });
            });
            });
        });
    }
}

fn main() -> eframe::Result<()> {
    let config = VisualConfig::adwaita_light()
        .with_accent(AdwAccent::Blue)
        .with_system_dark_preference();

    eframe::run_native(
        "Visual Library Demo",
        config.native_options("org.olen1962.visual-library-demo", [900.0, 720.0]),
        Box::new(move |cc| {
            config.apply(cc);
            Ok(Box::new(DemoApp::new(config)))
        }),
    )
}
