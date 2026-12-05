//! # ball.rs
//! Bola do jogo: física, sub-stepping, ressalto na raquete e desenho com brilho.

use crate::constants::*;
use eframe::egui;

#[derive(Clone)]
pub struct Ball {
    pub pos: egui::Pos2,
    pub vel: egui::Vec2,
    pub raio: f32,
    pub velocidade: f32,
    pub ativa: bool,
    pub presa_raquete: bool,
    pub offset_ima: f32,
}

impl Ball {
    pub fn novo() -> Self {
        Self {
            pos: egui::Pos2::new(LARGURA_JOGO * 0.5, RAQUETE_Y - BOLA_RAIO - 2.0),
            vel: egui::Vec2::ZERO,
            raio: BOLA_RAIO,
            velocidade: BOLA_VELOCIDADE_BASE,
            ativa: false,
            presa_raquete: true,
            offset_ima: 0.0,
        }
    }

    pub fn desenhar(&self, painter: &egui::Painter, cursor: egui::Pos2, cores: &Cores) {
        if !self.ativa && !self.presa_raquete {
            return;
        }

        let centro = cursor + self.pos.to_vec2();

        // Brilho externo (várias camadas decrescentes)
        for i in 1..=3 {
            let raio_brilho = self.raio + i as f32 * 2.0;
            let alpha = 100u8.saturating_sub(i as u8 * 30);
            painter.circle_filled(
                centro,
                raio_brilho,
                egui::Color32::from_rgba_unmultiplied(
                    cores.bola_brilho.r(),
                    cores.bola_brilho.g(),
                    cores.bola_brilho.b(),
                    alpha,
                ),
            );
        }

        // Núcleo branco
        painter.circle_filled(centro, self.raio, cores.bola_nucleo);
    }

    pub fn top(&self) -> f32 {
        self.pos.y - self.raio
    }
}
