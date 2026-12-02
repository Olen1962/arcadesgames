//! # paddle.rs
//! Raquete do jogo: movimento, limites e desenho com efeito 3D.

use crate::constants::*;
use eframe::egui;

pub struct Paddle {
    pub rect: egui::Rect,
    pub largura_base: f32,
}

impl Paddle {
    pub fn novo() -> Self {
        Self {
            rect: egui::Rect::from_min_size(
                egui::Pos2::new((LARGURA_JOGO - RAQUETE_LARGURA_BASE) * 0.5, RAQUETE_Y),
                egui::Vec2::new(RAQUETE_LARGURA_BASE, RAQUETE_ALTURA),
            ),
            largura_base: RAQUETE_LARGURA_BASE,
        }
    }

    pub fn atualizar(&mut self, ctx: &egui::Context, dt: f32) {
        let input = ctx.input(|i| {
            let mut v = 0.0;
            if i.key_down(egui::Key::ArrowLeft) || i.key_down(egui::Key::A) {
                v -= 1.0;
            }
            if i.key_down(egui::Key::ArrowRight) || i.key_down(egui::Key::D) {
                v += 1.0;
            }
            v
        });

        let dx = input * RAQUETE_VELOCIDADE * dt;
        let mut novo_x = self.rect.min.x + dx;
        novo_x = novo_x.clamp(
            MARGEM_ESQUERDA,
            LARGURA_JOGO - self.rect.width() - MARGEM_ESQUERDA,
        );
        self.rect = egui::Rect::from_min_size(
            egui::Pos2::new(novo_x, self.rect.min.y),
            self.rect.size(),
        );
    }

    pub fn desenhar(&self, painter: &egui::Painter, cursor: egui::Pos2, cores: &Cores) {
        let r = egui::Rect::from_min_size(
            cursor + self.rect.min.to_vec2(),
            self.rect.size(),
        );

        // Sombra projetada (efeito 3D)
        let sombra = r.translate(egui::Vec2::new(2.0, 2.0));
        painter.rect_filled(sombra, 3.0, cores.raquete_sombra);

        // Corpo da raquete
        painter.rect_filled(r, 3.0, cores.raquete_corpo);

        // Borda superior/esquerda (brilho)
        painter.rect_stroke(
            r,
            3.0,
            egui::Stroke::new(1.0_f32, cores.raquete_borda),
            egui::StrokeKind::Inside,
        );
    }

    pub fn center_x(&self) -> f32 {
        self.rect.center().x
    }

    pub fn top(&self) -> f32 {
        self.rect.top()
    }

    pub fn bottom(&self) -> f32 {
        self.rect.bottom()
    }

    pub fn left(&self) -> f32 {
        self.rect.left()
    }

    pub fn right(&self) -> f32 {
        self.rect.right()
    }

    pub fn largura_atual(&self) -> f32 {
        self.rect.width()
    }

    pub fn set_largura(&mut self, nova: f32) {
        self.rect = egui::Rect::from_min_size(
            self.rect.min,
            egui::Vec2::new(nova, RAQUETE_ALTURA),
        );
    }
}
