//! # powerups.rs
//! Cápsulas de poderes que caem dos tijolos destruídos.
//! Letras: M=Multiball, A=Alargamento, D=Bola Destruidora, C=Canhão, V=Vida, S=Velocidade Lenta

use crate::constants::*;
use crate::paddle::Paddle;
use eframe::egui;

pub struct PowerUp {
    pub pos: egui::Pos2,
    pub vel: egui::Vec2,
    pub tipo: TipoPowerUp,
    pub ativo: bool,
    pub raio: f32,
    pub letra: char,
    pub cor: egui::Color32,
}

impl PowerUp {
    pub fn novo(pos: egui::Pos2, tipo: TipoPowerUp, seed: &mut u32) -> Self {
        let vel_x = (*seed as f32).sin() * 40.0 - 20.0;
        *seed = seed.wrapping_mul(1103515245).wrapping_add(12345);

        let (letra, cor) = match tipo {
            TipoPowerUp::Multibola => ('M', egui::Color32::from_rgb(0xFF, 0xE4, 0x5C)),
            TipoPowerUp::RaqueteLarga => ('A', egui::Color32::from_rgb(0x2E, 0xC2, 0x7E)),
            TipoPowerUp::VelocidadeLenta => ('S', egui::Color32::from_rgb(0x78, 0xAE, 0xED)),
            TipoPowerUp::VidaExtra => ('V', egui::Color32::from_rgb(0xF6, 0x61, 0x51)),
            TipoPowerUp::BolaDestruidora => ('D', egui::Color32::from_rgb(0xE0, 0x1B, 0x24)),
            TipoPowerUp::Canhao => ('C', egui::Color32::from_rgb(0xFF, 0xD7, 0x00)),
            TipoPowerUp::RaquetePequena => ('R', egui::Color32::from_rgb(0xD5, 0x61, 0x99)),
            TipoPowerUp::Ima => ('I', egui::Color32::from_rgb(0x00, 0xD9, 0xFF)),
        };

        Self {
            pos,
            vel: egui::Vec2::new(vel_x, POWERUP_VELOCIDADE_QUEDA),
            tipo,
            ativo: true,
            raio: POWERUP_RAIO * 2.0,
            letra,
            cor,
        }
    }

    pub fn atualizar(&mut self, dt: f32) {
        self.pos += self.vel * dt;

        let limite_esquerdo = MARGEM_ESQUERDA + self.raio;
        let limite_direito = LARGURA_JOGO - MARGEM_ESQUERDA - self.raio;

        if self.pos.x < limite_esquerdo {
            self.pos.x = limite_esquerdo;
            self.vel.x = self.vel.x.abs();
        } else if self.pos.x > limite_direito {
            self.pos.x = limite_direito;
            self.vel.x = -self.vel.x.abs();
        }
    }

    pub fn desenhar(&self, painter: &egui::Painter, offset: egui::Pos2) {
        if !self.ativo {
            return;
        }

        let centro = offset + self.pos.to_vec2();
        let vertices = gema_vertices(centro, self.raio, self.tipo);
        let sombra: Vec<egui::Pos2> = vertices
            .iter()
            .map(|p| *p + egui::Vec2::new(1.5, 2.0))
            .collect();

        painter.add(egui::Shape::convex_polygon(
            sombra,
            egui::Color32::from_rgba_unmultiplied(0, 0, 0, 110),
            egui::Stroke::NONE,
        ));
        painter.add(egui::Shape::convex_polygon(
            vertices.clone(),
            self.cor,
            egui::Stroke::new(1.2_f32, egui::Color32::WHITE),
        ));

        // Facetas internas para dar volume de pedra lapidada.
        for (i, ponto) in vertices.iter().enumerate() {
            if i % 2 == 0 {
                painter.line_segment(
                    [centro, *ponto],
                    egui::Stroke::new(
                        0.7_f32,
                        egui::Color32::from_rgba_unmultiplied(255, 255, 255, 150),
                    ),
                );
            }
        }
        let centro_luz = egui::Rect::from_center_size(
            centro - egui::Vec2::new(self.raio * 0.18, self.raio * 0.22),
            egui::Vec2::splat(self.raio * 0.42),
        );
        painter.rect_filled(
            centro_luz,
            1.5,
            egui::Color32::from_rgba_unmultiplied(255, 255, 255, 65),
        );
    }

    pub fn verificar_apanha(&self, paddle: &Paddle) -> bool {
        if !self.ativo {
            return false;
        }

        // Colisão círculo/rectângulo: toda a largura da raquete pode apanhar a cápsula.
        let ponto_proximo = egui::Pos2::new(
            self.pos.x.clamp(paddle.rect.left(), paddle.rect.right()),
            self.pos.y.clamp(paddle.rect.top(), paddle.rect.bottom()),
        );
        (self.pos - ponto_proximo).length_sq() <= self.raio * self.raio
    }
}

/// Devolve o contorno de uma lapidação diferente para cada power-up.
fn gema_vertices(centro: egui::Pos2, raio: f32, tipo: TipoPowerUp) -> Vec<egui::Pos2> {
    let pontos: &[(f32, f32)] = match tipo {
        // Hexágono
        TipoPowerUp::Multibola => &[
            (-0.55, -0.85), (0.55, -0.85), (1.0, 0.0),
            (0.55, 0.85), (-0.55, 0.85), (-1.0, 0.0),
        ],
        // Octógono
        TipoPowerUp::RaqueteLarga => &[
            (-0.42, -1.0), (0.42, -1.0), (1.0, -0.42), (1.0, 0.42),
            (0.42, 1.0), (-0.42, 1.0), (-1.0, 0.42), (-1.0, -0.42),
        ],
        // Redonda
        TipoPowerUp::VelocidadeLenta => &[
            (0.0, -1.0), (0.5, -0.87), (0.87, -0.5), (1.0, 0.0),
            (0.87, 0.5), (0.5, 0.87), (0.0, 1.0), (-0.5, 0.87),
            (-0.87, 0.5), (-1.0, 0.0), (-0.87, -0.5), (-0.5, -0.87),
        ],
        // Princess (quadrada)
        TipoPowerUp::VidaExtra => &[
            (-0.72, -0.72), (0.72, -0.72), (0.72, 0.72), (-0.72, 0.72),
        ],
        // Kite
        TipoPowerUp::BolaDestruidora => &[
            (0.0, -1.0), (0.88, -0.12), (0.55, 0.62), (0.0, 1.0),
            (-0.55, 0.62), (-0.88, -0.12),
        ],
        // Marquise
        TipoPowerUp::Canhao => &[
            (0.0, -1.0), (0.62, -0.55), (1.0, 0.0), (0.62, 0.55),
            (0.0, 1.0), (-0.62, 0.55), (-1.0, 0.0), (-0.62, -0.55),
        ],
        // Emerald (cantos truncados)
        TipoPowerUp::RaquetePequena => &[
            (-0.48, -1.0), (0.48, -1.0), (1.0, -0.48), (1.0, 0.48),
            (0.48, 1.0), (-0.48, 1.0), (-1.0, 0.48), (-1.0, -0.48),
        ],
        // Oval
        TipoPowerUp::Ima => &[
            (0.0, -1.0), (0.58, -0.82), (0.9, -0.42), (1.0, 0.0),
            (0.9, 0.42), (0.58, 0.82), (0.0, 1.0), (-0.58, 0.82),
            (-0.9, 0.42), (-1.0, 0.0), (-0.9, -0.42), (-0.58, -0.82),
        ],
    };

    pontos.iter()
        .map(|(x, y)| centro + egui::Vec2::new(x * raio, y * raio))
        .collect()
}

pub struct PowerUps {
    pub items: Vec<PowerUp>,
}

impl PowerUps {
    pub fn novo() -> Self {
        Self { items: Vec::new() }
    }

    pub fn atualizar_todos(&mut self, dt: f32) {
        for pu in self.items.iter_mut() {
            if pu.ativo {
                pu.atualizar(dt);
            }
        }
    }

    pub fn desenhar_todos(&self, painter: &egui::Painter, offset: egui::Pos2) {
        for pu in self.items.iter() {
            pu.desenhar(painter, offset);
        }
    }

    pub fn verificar_apanha_todos(&mut self, paddle: &Paddle) -> Option<TipoPowerUp> {
        for pu in self.items.iter_mut() {
            if pu.ativo && pu.verificar_apanha(paddle) {
                pu.ativo = false;
                return Some(pu.tipo);
            }
        }
        None
    }

    pub fn limpar_fora_ecra(&mut self) {
        self.items.retain(|p| p.ativo && p.pos.y < ALTURA_JOGO + 50.0);
    }
}
