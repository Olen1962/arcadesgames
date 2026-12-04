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
                egui::TopBottomPanel::bottom("game_controls")
                    .exact_height(30.0)
                    .frame(egui::Frame::NONE)
                    .show(ctx, |ui| {
                        ui.with_layout(
                            egui::Layout::left_to_right(egui::Align::Center)
                                .with_main_justify(true),
                            |ui| {
                                let verde = egui::Color32::from_rgb(0x00, 0xFF, 0x80);
                                let amarelo = egui::Color32::from_rgb(0xFF, 0xEB, 0x00);
                                let rosa = egui::Color32::from_rgb(0xFF, 0x55, 0xCC);
                                let texto = egui::Color32::from_rgb(0xD0, 0xD0, 0xD8);
                                let separador = egui::Color32::from_rgb(0x65, 0x65, 0x75);

                                ui.label(egui::RichText::new("SETAS/A-D").size(13.0).strong().color(verde));
                                ui.label(egui::RichText::new("mover").size(13.0).color(texto));
                                ui.label(egui::RichText::new("•").color(separador));
                                ui.label(egui::RichText::new("ESPAÇO").size(13.0).strong().color(amarelo));
                                ui.label(egui::RichText::new("lançar/disparar").size(13.0).color(texto));
                                ui.label(egui::RichText::new("•").color(separador));
                                ui.label(egui::RichText::new("P").size(13.0).strong().color(rosa));
                                ui.label(egui::RichText::new("pausar").size(13.0).color(texto));
                                ui.label(egui::RichText::new("•").color(separador));
                                ui.label(egui::RichText::new("M").size(13.0).strong().color(verde));
                                ui.label(egui::RichText::new("menu").size(13.0).color(texto));
                                ui.label(egui::RichText::new("•").color(separador));
                                ui.label(egui::RichText::new("Q").size(13.0).strong().color(amarelo));
                                ui.label(egui::RichText::new("sair").size(13.0).color(texto));
                            },
                        );
                    });

                egui::CentralPanel::default()
                    .frame(egui::Frame::NONE)
                    .show(ctx, |ui| {
                        jogo.update(ctx, _frame);
                        jogo.desenhar(ui, &self.cores);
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
