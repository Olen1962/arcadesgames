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

        // A fuselagem mantém a proporção; são as asas que abrem ou recolhem.
        let centro = r.center().x;
        let y = r.top();
        let h = r.height();
        let meia_envergadura = r.width() * 0.5;
        let meia_fuselagem = (self.largura_base * 0.22).min(meia_envergadura * 0.34);
        let ombro_y = y + h * 0.38;
        let bordo_traseiro_y = y + h * 0.88;

        let sombra = egui::Vec2::new(2.0, 2.0);
        let asa_cor = if self.esta_atordoado() {
            egui::Color32::from_rgb(0x8F, 0x18, 0x28)
        } else {
            cores.raquete_sombra
        };

        for lado in [-1.0_f32, 1.0] {
            let raiz = egui::Pos2::new(centro + lado * meia_fuselagem, ombro_y);
            let ponta = egui::Pos2::new(
                centro + lado * meia_envergadura,
                y + h * 0.62,
            );
            let bordo_externo = egui::Pos2::new(
                centro + lado * meia_envergadura * 0.88,
                bordo_traseiro_y,
            );
            let raiz_traseira =
                egui::Pos2::new(centro + lado * meia_fuselagem * 0.82, y + h * 0.82);

            let asa = vec![raiz, ponta, bordo_externo, raiz_traseira];
            let sombra_asa: Vec<egui::Pos2> =
                asa.iter().map(|p| *p + sombra).collect();

            painter.add(egui::Shape::convex_polygon(
                sombra_asa,
                asa_cor,
                egui::Stroke::NONE,
            ));
            painter.add(egui::Shape::convex_polygon(
                asa,
                corpo,
                egui::Stroke::new(1.4_f32, borda),
            ));

            // Articulação luminosa e motor na extremidade de cada asa.
            painter.circle_filled(
                ponta,
                (h * 0.10).max(1.5),
                egui::Color32::from_rgb(0xFF, 0xE4, 0x45),
            );
            painter.line_segment(
                [
                    egui::Pos2::new(ponta.x, ponta.y + h * 0.08),
                    egui::Pos2::new(ponta.x, ponta.y + h * 0.28),
                ],
                egui::Stroke::new(2.0_f32, egui::Color32::from_rgb(0x00, 0xFF, 0x66)),
            );
        }

        // Fuselagem central: mantém-se igual em qualquer configuração das asas.
        let nariz = egui::Pos2::new(centro, y);
        let traseira_esq = egui::Pos2::new(centro - meia_fuselagem, y + h * 0.88);
        let traseira_dir = egui::Pos2::new(centro + meia_fuselagem, y + h * 0.88);
        let fuselagem = vec![
            nariz,
            egui::Pos2::new(centro + meia_fuselagem * 0.72, y + h * 0.48),
            traseira_dir,
            traseira_esq,
            egui::Pos2::new(centro - meia_fuselagem * 0.72, y + h * 0.48),
        ];
        let sombra_fuselagem: Vec<egui::Pos2> =
            fuselagem.iter().map(|p| *p + sombra).collect();

        painter.add(egui::Shape::convex_polygon(
            sombra_fuselagem,
            cores.raquete_sombra,
            egui::Stroke::NONE,
        ));
        painter.add(egui::Shape::convex_polygon(
            fuselagem,
            corpo,
            egui::Stroke::new(1.6_f32, borda),
        ));

        // Cabina fixa no eixo da nave.
        let cabina = egui::Rect::from_center_size(
            egui::Pos2::new(centro, y + h * 0.48),
            egui::Vec2::new(meia_fuselagem * 0.72, h * 0.38),
        );
        painter.rect_filled(
            cabina,
            h * 0.16,
            egui::Color32::from_rgb(0x00, 0xD9, 0xFF),
        );
        painter.rect_stroke(
            cabina,
            h * 0.16,
            egui::Stroke::new(1.0_f32, egui::Color32::WHITE),
            egui::StrokeKind::Inside,
        );

        if self.esta_atordoado() && (ctx_time() * 10.0).sin() > 0.0 {
            painter.line_segment(
                [r.left_bottom(), r.right_bottom()],
                egui::Stroke::new(2.0_f32, egui::Color32::YELLOW),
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
        let centro = self.rect.center().x;
        let largura = nova.clamp(self.largura_base * 0.6, self.largura_base * 1.5);
        let x = (centro - largura * 0.5).clamp(
            MARGEM_ESQUERDA,
            LARGURA_JOGO - largura - MARGEM_ESQUERDA,
        );
        self.rect = egui::Rect::from_min_size(
            egui::Pos2::new(x, self.rect.top()),
            egui::Vec2::new(largura, RAQUETE_ALTURA),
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
