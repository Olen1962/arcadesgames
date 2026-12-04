//! # paddle.rs
//! Raquete do jogo: movimento, limites, desenho com efeito 3D e estado de atordoamento.

use crate::constants::*;
use eframe::egui;

pub struct Paddle {
    pub rect: egui::Rect,
    pub largura_base: f32,
    pub tempo_atordoado: f32, // segundos restantes de atordoamento (0 = normal)
}

impl Paddle {
    pub fn novo() -> Self {
        Self {
            rect: egui::Rect::from_min_size(
                egui::Pos2::new((LARGURA_JOGO - RAQUETE_LARGURA_BASE) * 0.5, RAQUETE_Y),
                egui::Vec2::new(RAQUETE_LARGURA_BASE, RAQUETE_ALTURA),
            ),
            largura_base: RAQUETE_LARGURA_BASE,
            tempo_atordoado: 0.0,
        }
    }

    /// Atordoa a raquete por `segundos` (ex: atingida por bomba)
    pub fn atordoar(&mut self, segundos: f32) {
        self.tempo_atordoado = segundos;
    }

    pub fn esta_atordoado(&self) -> bool {
        self.tempo_atordoado > 0.0
    }

    pub fn atualizar(&mut self, ctx: &egui::Context, dt: f32) {
        // Reduzir tempo de atordoamento
        if self.tempo_atordoado > 0.0 {
            self.tempo_atordoado = (self.tempo_atordoado - dt).max(0.0);
        }

        // Se está atordoado, năo responde a teclas (raquete paralisada)
        if self.esta_atordoado() {
            return;
        }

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

        let corpo = if self.esta_atordoado() {
            cores.inimigo_bomba
        } else {
            cores.raquete_corpo
        };
        let borda = if self.esta_atordoado() {
            egui::Color32::RED
        } else {
            cores.raquete_borda
        };

        let x = r.left();
        let y = r.top();
        let w = r.width();
        let h = r.height();

        // Sombra da nave.
        let sombra = egui::Vec2::new(2.0, 2.0);
        let pontos_nave = vec![
            egui::Pos2::new(x + w * 0.50, y),
            egui::Pos2::new(x + w * 0.68, y + h * 0.38),
            egui::Pos2::new(x + w, y + h * 0.78),
            egui::Pos2::new(x + w * 0.82, y + h),
            egui::Pos2::new(x + w * 0.18, y + h),
            egui::Pos2::new(x, y + h * 0.78),
            egui::Pos2::new(x + w * 0.32, y + h * 0.38),
        ];
        let sombra_pontos: Vec<egui::Pos2> =
            pontos_nave.iter().map(|p| *p + sombra).collect();
        painter.add(egui::Shape::convex_polygon(
            sombra_pontos,
            cores.raquete_sombra,
            egui::Stroke::NONE,
        ));

        // Casco principal da nave.
        painter.add(egui::Shape::convex_polygon(
            pontos_nave,
            corpo,
            egui::Stroke::new(1.5, borda),
        ));

        // Cabina central.
        let cabina = egui::Rect::from_center_size(
            egui::Pos2::new(x + w * 0.50, y + h * 0.48),
            egui::Vec2::new(w * 0.16, h * 0.42),
        );
        painter.rect_filled(cabina, h * 0.20, egui::Color32::from_rgb(0x00, 0xD9, 0xFF));
        painter.rect_stroke(
            cabina,
            h * 0.20,
            egui::Stroke::new(1.0, egui::Color32::WHITE),
            egui::StrokeKind::Inside,
        );

        // Motores laterais e luzes de propulsão.
        for lado in [-1.0_f32, 1.0_f32] {
            let motor_x = x + w * (0.50 + lado * 0.34);
            painter.line_segment(
                [
                    egui::Pos2::new(motor_x, y + h * 0.72),
                    egui::Pos2::new(motor_x, y + h * 1.12),
                ],
                egui::Stroke::new(2.0, egui::Color32::from_rgb(0x00, 0xFF, 0x66)),
            );
            painter.circle_filled(
                egui::Pos2::new(motor_x, y + h * 0.72),
                h * 0.10,
                egui::Color32::from_rgb(0xFF, 0xE4, 0x45),
            );
        }

        // Alerta visual enquanto a nave está atordoada.
        if self.esta_atordoado() && (ctx_time() * 10.0).sin() > 0.0 {
            painter.line_segment(
                [r.left_bottom(), r.right_bottom()],
                egui::Stroke::new(2.0, egui::Color32::YELLOW),
            );
        }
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

/// Helper para obter o tempo egui (usado para pulsar o efeito de atordoamento)
fn ctx_time() -> f32 {
    // Usamos o tempo do sistema como aproximaçăo para o efeito visual pulsante
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs_f32())
        .unwrap_or(0.0)
}
