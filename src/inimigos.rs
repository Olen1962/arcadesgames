//! # inimigos.rs
//! Entidades flutuantes com comportamentos aperfeiçoados:
//! - Corpo Espacial: flutuação irregular, muda direção aleatoriamente
//! - Alien: voo em padrão, pode mergulhar em direção à raquete
//! - Bomba: flutua, cai lentamente, atordoa a raquete ao colidir

use crate::ball::Ball;
use crate::constants::*;
use crate::paddle::Paddle;
use eframe::egui;

/// Estado de movimento de um inimigo
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum EstadoMovimento {
    Flutuar,    // movimento normal
    Mergulhar,  // alien a mergulhar em direção à raquete
    Caiu,       // bomba a cair
}

pub struct Inimigo {
    pub pos: egui::Pos2,
    pub vel: egui::Vec2,
    pub raio: f32,
    pub tipo: TipoInimigo,
    pub ativo: bool,
    pub timer: f32,
    pub estado: EstadoMovimento,
    pub tempo_atordoamento: f32, // para bombas: tempo restante de atordoamento
}

impl Inimigo {
    pub fn novo(pos: egui::Pos2, tipo: TipoInimigo, velocidade_base: f32) -> Self {
        let estado = match tipo {
            TipoInimigo::CorpoEspacial => EstadoMovimento::Flutuar,
            TipoInimigo::Alien => EstadoMovimento::Flutuar,
            TipoInimigo::Bomba => EstadoMovimento::Flutuar,
        };

        Self {
            pos,
            vel: egui::Vec2::new(velocidade_base, 20.0),
            raio: INIMIGO_RAIO,
            tipo,
            ativo: true,
            timer: 0.0,
            estado,
            tempo_atordoamento: 0.0,
        }
    }

    pub fn atualizar(&mut self, dt: f32, paddle_y: f32) {
        if !self.ativo {
            return;
        }

        self.timer += dt;

        match self.tipo {
            TipoInimigo::CorpoEspacial => self.atualizar_corpo_espacial(dt),
            TipoInimigo::Alien => self.atualizar_alien(dt, paddle_y),
            TipoInimigo::Bomba => self.atualizar_bomba(dt),
        }

        // Rebotar nas paredes laterais do campo de jogo
        if self.pos.x - self.raio < MARGEM_ESQUERDA
            || self.pos.x + self.raio > LARGURA_JOGO - MARGEM_ESQUERDA
        {
            self.vel.x *= -1.0;
        }

        // Remover se sair do ecrã
        if self.pos.y > ALTURA_JOGO + 50.0 {
            self.ativo = false;
        }
    }

    fn atualizar_corpo_espacial(&mut self, dt: f32) {
        // Flutuação irregular: muda direção periodicamente
        if self.timer > 1.5 {
            self.timer = 0.0;
            // Mudança aleatória de direção Y baseada no timer
            self.vel.y = (self.timer.sin() * 60.0) + 20.0;
            // Pequena variação na X
            self.vel.x += self.timer.cos() * 30.0 - 15.0;
            self.vel.x = self.vel.x.clamp(-80.0, 80.0);
        }
        self.pos += self.vel * dt;
    }

    fn atualizar_alien(&mut self, dt: f32, paddle_y: f32) {
        // Alien: flutua e ocasionalmente mergulha em direção à raquete
        match self.estado {
            EstadoMovimento::Flutuar => {
                self.pos += self.vel * dt;
                // Períodicamente iniciar mergulho
                if self.timer > 4.0 {
                    self.timer = 0.0;
                    self.estado = EstadoMovimento::Mergulhar;
                    // Direção do mergulho: em direção abaixo (em direçăo ŕ raquete)
                    self.vel = egui::Vec2::new(0.0, 120.0);
                }
            }
            EstadoMovimento::Mergulhar => {
                self.pos += self.vel * dt;
                // Se atingiu a zona da raquete ou passou dela, voltar a flutuar
                if self.pos.y > paddle_y + 40.0 {
                    self.estado = EstadoMovimento::Flutuar;
                    self.vel = egui::Vec2::new(60.0, 20.0);
                    self.timer = 0.0;
                }
            }
            EstadoMovimento::Caiu => {} // aliens nunca entram neste estado
        }
    }

    fn atualizar_bomba(&mut self, dt: f32) {
        // Bomba: flutua lentamente e cai progressivamente
        match self.estado {
            EstadoMovimento::Flutuar => {
                self.pos += self.vel * dt;
                // Após algum tempo, começar a cair mais rápido
                if self.timer > 3.0 {
                    self.timer = 0.0;
                    self.estado = EstadoMovimento::Caiu;
                    self.vel = egui::Vec2::new(0.0, 80.0);
                }
            }
            EstadoMovimento::Caiu => {
                self.pos += self.vel * dt;
                // Acelerar ligeiramente a queda
                self.vel.y += 40.0 * dt;
            }
            EstadoMovimento::Mergulhar => {} // bombas nunca entram neste estado
        }
    }

    pub fn desenhar(&self, painter: &egui::Painter, offset: egui::Pos2, cores: &Cores) {
        if !self.ativo {
            return;
        }

        let centro = offset + self.pos.to_vec2();
        let cor = match self.tipo {
            TipoInimigo::CorpoEspacial => cores.inimigo_corpo_espacial,
            TipoInimigo::Alien => cores.inimigo_alien,
            TipoInimigo::Bomba => cores.inimigo_bomba,
        };

        // Sombra
        let sombra = centro + egui::Vec2::new(1.0, 1.0);
        painter.circle_filled(sombra, self.raio, egui::Color32::from_rgba_unmultiplied(0, 0, 0, 80));

        // Corpo
        painter.circle_filled(centro, self.raio, cor);
        painter.circle_stroke(
            centro,
            self.raio,
            egui::Stroke::new(1.0_f32, egui::Color32::WHITE),
        );

        // Indicador visual por tipo
        match self.tipo {
            TipoInimigo::Bomba => {
                // Linha de contagem (fusível) na bomba
                let fuselagem = centro + egui::Vec2::new(0.0, -self.raio - 2.0);
                painter.line_segment(
                    [centro, fuselagem],
                    egui::Stroke::new(1.0_f32, egui::Color32::YELLOW),
                );
            }
            TipoInimigo::Alien => {
                // Dois "olhos" no alien
                let olho_esq = centro + egui::Vec2::new(-4.0, -2.0);
                let olho_dir = centro + egui::Vec2::new(4.0, -2.0);
                painter.circle_filled(olho_esq, 2.0, egui::Color32::BLACK);
                painter.circle_filled(olho_dir, 2.0, egui::Color32::BLACK);
            }
            TipoInimigo::CorpoEspacial => {
                // Anel externo para corpo espacial
                painter.circle_stroke(
                    centro,
                    self.raio + 3.0,
                    egui::Stroke::new(1.0_f32, cores.inimigo_corpo_espacial.linear_multiply(0.5)),
                );
            }
        }
    }

    pub fn colide_com_raquete(&self, paddle: &Paddle) -> bool {
        if !self.ativo {
            return false;
        }
        let mais_proximo = egui::Pos2::new(
            self.pos.x.clamp(paddle.left(), paddle.right()),
            self.pos.y.clamp(paddle.top(), paddle.bottom()),
        );
        (self.pos - mais_proximo).length() < self.raio + RAQUETE_ALTURA * 0.5
    }

    pub fn colide_com_bola(&self, ball: &Ball) -> bool {
        if !self.ativo {
            return false;
        }
        (ball.pos - self.pos).length() < ball.raio + self.raio
    }

    /// Se é uma bomba, devolve o tempo de atordoamento
    pub fn tempo_atordoamento_bomba(&self) -> f32 {
        if self.tipo == TipoInimigo::Bomba {
            BOMBA_TEMPO_ATORDOAMENTO
        } else {
            0.0
        }
    }
}

pub struct Inimigos {
    pub items: Vec<Inimigo>,
}

impl Inimigos {
    pub fn novo_nivel_1(nivel: i32) -> Self {
        let qtd = 2 + (nivel / 2).min(6); // mais inimigos por nível
        let mut items = Vec::with_capacity(qtd as usize);

        for i in 0..qtd {
            let tipo = match i % 3 {
                0 => TipoInimigo::CorpoEspacial,
                1 => TipoInimigo::Alien,
                _ => TipoInimigo::Bomba,
            };
            let pos = egui::Pos2::new(
                MARGEM_ESQUERDA + 60.0 + i as f32 * 110.0,
                MARGEM_TOPO + 80.0 + (i % 2) as f32 * 40.0,
            );
            let velocidade = INIMIGO_VELOCIDADE_BASE + nivel as f32 * 8.0;
            items.push(Inimigo::novo(pos, tipo, velocidade));
        }

        Self { items }
    }

    pub fn atualizar_todos(&mut self, dt: f32, paddle_y: f32) {
        for inimigo in self.items.iter_mut() {
            if inimigo.ativo {
                inimigo.atualizar(dt, paddle_y);
            }
        }
        self.items.retain(|i| i.ativo);
    }

    pub fn desenhar_todos(&self, painter: &egui::Painter, offset: egui::Pos2, cores: &Cores) {
        for inimigo in self.items.iter() {
            inimigo.desenhar(painter, offset, cores);
        }
    }

    pub fn tem_ativo(&self) -> bool {
        self.items.iter().any(|i| i.ativo)
    }
}
