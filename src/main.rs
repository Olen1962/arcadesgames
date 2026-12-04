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

use constants::{Cores, TipoPowerUp};

enum Tela {
    Menu,
    Jogo(ImpactGame),
}

struct ArcadeApp {
    tela: Tela,
    sair: bool,
    cores: Cores,
    powerups_ativos: [bool; 8],
}

impl Default for ArcadeApp {
    fn default() -> Self {
        Self {
            tela: Tela::Menu,
            sair: false,
            cores: Cores::neon(),
            powerups_ativos: [true; 8],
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
        let mut jogar_novamente = false;
        let mut fechar_jogo = false;

        match &mut self.tela {
            Tela::Menu => {
                desenhar_menu(ctx, &mut self.tela, &mut self.sair, &mut self.powerups_ativos);
            }
            Tela::Jogo(jogo) => {
                egui::CentralPanel::default()
                    .frame(egui::Frame::NONE)
                    .show(ctx, |ui| {
                        jogo.update(ctx, _frame);
                        jogo.desenhar(ui, &self.cores);
                    });

                if jogo.sair_para_menu {
                    voltar_menu = true;
                } else if jogo.terminou {
                    egui::Window::new("GAME OVER")
                        .collapsible(false)
                        .resizable(false)
                        .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
                        .show(ctx, |ui| {
                            ui.vertical_centered(|ui| {
                                ui.label(
                                    egui::RichText::new("FIM DE JOGO")
                                        .size(30.0)
                                        .strong()
                                        .color(egui::Color32::from_rgb(0xFF, 0x55, 0x55)),
                                );
                                ui.add_space(16.0);
                                if ui.button("Jogar novamente").clicked() {
                                    jogar_novamente = true;
                                }
                                if ui.button("Voltar ao menu").clicked() {
                                    voltar_menu = true;
                                }
                                if ui.button("Sair").clicked() {
                                    fechar_jogo = true;
                                }
                            });
                        });
                }
            }
        }

        if jogar_novamente {
            let selecionados = [
                TipoPowerUp::Multibola,
                TipoPowerUp::RaqueteLarga,
                TipoPowerUp::VelocidadeLenta,
                TipoPowerUp::VidaExtra,
                TipoPowerUp::BolaDestruidora,
                TipoPowerUp::Canhao,
                TipoPowerUp::RaquetePequena,
                TipoPowerUp::Ima,
            ]
            .into_iter()
            .zip(self.powerups_ativos.iter())
            .filter_map(|(tipo, ativo)| if *ativo { Some(tipo) } else { None })
            .collect();
            self.tela = Tela::Jogo(ImpactGame::novo(selecionados));
        } else if voltar_menu {
            self.tela = Tela::Menu;
        }

        if fechar_jogo {
            self.sair = true;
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

fn desenhar_menu(
    ctx: &egui::Context,
    tela: &mut Tela,
    sair: &mut bool,
    powerups_ativos: &mut [bool; 8],
) {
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
                    let selecionados = [
                        TipoPowerUp::Multibola,
                        TipoPowerUp::RaqueteLarga,
                        TipoPowerUp::VelocidadeLenta,
                        TipoPowerUp::VidaExtra,
                        TipoPowerUp::BolaDestruidora,
                        TipoPowerUp::Canhao,
                        TipoPowerUp::RaquetePequena,
                        TipoPowerUp::Ima,
                    ]
                    .into_iter()
                    .zip(powerups_ativos.iter())
                    .filter_map(|(tipo, ativo)| if *ativo { Some(tipo) } else { None })
                    .collect();
                    *tela = Tela::Jogo(ImpactGame::novo(selecionados));
                }
                ui.add_space(16.0);
                ui.label(
                    egui::RichText::new("Power-ups disponíveis")
                        .strong()
                        .size(15.0),
                );
                ui.label(
                    egui::RichText::new("Selecciona os poderes que ficam activos ao recolher cápsulas; os restantes dão pontos.")
                        .size(12.0)
                        .color(egui::Color32::from_rgb(0x9A, 0x99, 0x9E)),
                );
                ui.horizontal(|ui| {
                    if widgets::gtk_button_flat(ui, "Seleccionar todos").clicked() {
                        powerups_ativos.fill(true);
                    }
                    if widgets::gtk_button_flat(ui, "Nenhum").clicked() {
                        powerups_ativos.fill(false);
                    }
                });
                ui.horizontal_wrapped(|ui| {
                    ui.checkbox(&mut powerups_ativos[0], "Multibola (M)");
                    ui.checkbox(&mut powerups_ativos[1], "Raquete larga (A)");
                    ui.checkbox(&mut powerups_ativos[2], "Velocidade lenta (S)");
                    ui.checkbox(&mut powerups_ativos[3], "Vida extra (V)");
                    ui.checkbox(&mut powerups_ativos[4], "Bola destruidora (D)");
                    ui.checkbox(&mut powerups_ativos[5], "Canhão (C)");
                    ui.checkbox(&mut powerups_ativos[6], "Raquete pequena (R)");
                    ui.checkbox(&mut powerups_ativos[7], "Íman");
                });
                ui.add_space(12.0);
                if widgets::gtk_button_flat(ui, "Editor de níveis").clicked() {
                    widgets::adw_toast(ctx, "Editor de níveis ainda não implementado");
                }
            });

            ui.add_space(16.0);

        });
    });
}
