mod audio;
mod ball;
mod bricks;
mod constants;
mod impact;
mod impact_audio;
mod inimigos;
mod libs;
mod paddle;
mod powerups;

use eframe::egui;
use impact::ImpactGame;
use libs::{widgets, VisualConfig};

use constants::Cores;

enum Tela {
    Menu,
    Jogo(ImpactGame),
}

struct ArcadeApp {
    tela: Tela,
    sair: bool,
    cores: Cores,
}

impl Default for ArcadeApp {
    fn default() -> Self {
        Self {
            tela: Tela::Menu,
            sair: false,
            cores: Cores::neon(),
        }
    }
}

impl eframe::App for ArcadeApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if self.sair {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            return;
        }

        // Controlo global de teclado
        let input = ctx.input(|i| i.clone());
        if input.key_pressed(egui::Key::Escape) || input.key_pressed(egui::Key::Q) {
            self.sair = true;
            return;
        }

        let mut voltar_menu = false;

        match &mut self.tela {
            Tela::Menu => {
                desenhar_menu(ctx, &mut self.tela, &mut self.sair);
            }
            Tela::Jogo(jogo) => {
                egui::CentralPanel::default()
                    .frame(egui::Frame::NONE)
                    .show(ctx, |ui| {
                        let altura_ajuda = 30.0;
                        let tamanho_jogo = egui::vec2(
                            ui.available_width(),
                            (ui.available_height() - altura_ajuda).max(0.0),
                        );

                        ui.allocate_ui(tamanho_jogo, |ui_jogo| {
                            jogo.update(ctx, _frame);
                            jogo.desenhar(ui_jogo, &self.cores);
                        });

                        ui.add_space(2.0);
                        ui.horizontal(|ui| {
                            ui.add_space(
                                ((ui.available_width()
                                    - ui.fonts(|f| f.glyph_width(
                                        &egui::FontId::proportional(13.0),
                                        "SETAS/A-D: mover • ESPAÇO: lançar/disparar • P: pausar • M: menu • Q: sair",
                                    )))
                                    * 0.5)
                                    .max(0.0),
                            );
                            ui.label(
                                egui::RichText::new(
                                    "SETAS/A-D: mover • ESPAÇO: lançar/disparar • P: pausar • M: menu • Q: sair",
                                )
                                .size(13.0)
                                .color(egui::Color32::from_rgb(0x9A, 0x99, 0x9E)),
                            );
                        });
                    });

                if jogo.sair_para_menu {
                    voltar_menu = true;
                } else if jogo.terminou && jogo.tempo_mensagem <= 0.0 {
                    voltar_menu = true;
                }
            }
        }

        if voltar_menu {
            self.tela = Tela::Menu;
        }
    }
}

fn main() -> eframe::Result<()> {
    let cfg = VisualConfig::load_freebsd_xfce().with_accent(libs::AdwAccent::Blue);
    eframe::run_native(
        "Arcade Games",
        cfg.native_options("org.olen1962.arcadegames", [980.0, 660.0]),
        Box::new(|cc| {
            cfg.apply(cc);
            Ok(Box::new(ArcadeApp::default()))
        }),
    )
}

fn desenhar_menu(ctx: &egui::Context, tela: &mut Tela, sair: &mut bool) {
    widgets::adw_application_window(ctx, |ui| {
        widgets::adw_header_bar(
            ui,
            "Arcade Games",
            Some("Impact! • Breakout estilo ZX Spectrum 1988"),
            |_ui| {},
            |ui| {
                if widgets::gtk_button_destructive(ui, "Sair").clicked() {
                    *sair = true;
                }
            },
        );

        ui.add_space(24.0);

        widgets::adw_clamp(ui, 520.0, |ui| {
            ui.vertical_centered(|ui| {
                ui.add_space(20.0);
                ui.label(
                    egui::RichText::new("Impact!")
                        .heading()
                        .strong()
                        .size(32.0),
                );
                ui.add_space(8.0);
                ui.label(
                    egui::RichText::new("Ação arcade estilo Breakout")
                        .size(16.0)
                        .color(egui::Color32::from_rgb(0x9A, 0x99, 0x9E)),
                );
                ui.add_space(24.0);

                if widgets::gtk_button_suggested(ui, "Jogar Impact!").clicked() {
                    *tela = Tela::Jogo(ImpactGame::novo());
                }
                ui.add_space(12.0);
                if widgets::gtk_button_flat(ui, "Editor de níveis").clicked() {
                    widgets::adw_toast(ctx, "Editor de níveis ainda não implementado");
                }
            });

            ui.add_space(16.0);

            widgets::adw_banner(
                ui,
                "SETAS/A-D: mover • ESPAÇO: lançar/disparar • P: pausar • M: menu • Q: sair",
                None,
            );
        });
    });
}
