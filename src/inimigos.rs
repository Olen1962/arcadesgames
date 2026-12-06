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
    forma: usize,
    cor: egui::Color32,
}

impl Inimigo {
    pub fn novo(pos: egui::Pos2, tipo: TipoInimigo, velocidade_base: f32) -> Self {
        let estado = match tipo {
            TipoInimigo::CorpoEspacial => EstadoMovimento::Flutuar,
            TipoInimigo::Alien => EstadoMovimento::Flutuar,
            TipoInimigo::Bomba => EstadoMovimento::Flutuar,
        };

        let chave = (pos.x.to_bits() ^ pos.y.to_bits().rotate_left(13) ^ (tipo as u32).wrapping_mul(0x9E3779B9)).max(1);
        let mut aleatorio = chave;
        aleatorio ^= aleatorio << 13;
        aleatorio ^= aleatorio >> 17;
        aleatorio ^= aleatorio << 5;
        let forma = (aleatorio as usize) % 7;
        let cor = match aleatorio % 6 {
            0 => egui::Color32::from_rgb(70, 220, 255),
            1 => egui::Color32::from_rgb(190, 100, 255),
            2 => egui::Color32::from_rgb(80, 255, 170),
            3 => egui::Color32::from_rgb(255, 100, 180),
            4 => egui::Color32::from_rgb(255, 190, 70),
            _ => egui::Color32::from_rgb(120, 150, 255),
        };

        Self {
            pos,
            vel: egui::Vec2::new(velocidade_base, 20.0),
            raio: INIMIGO_RAIO,
            tipo,
            ativo: true,
            timer: 0.0,
            estado,
            forma,
            cor,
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
        // Oscilação vertical contínua; o movimento horizontal ressalta nas paredes.
        self.vel.y = (self.timer * 2.0).sin() * 60.0;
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

    pub fn desenhar(&self, painter: &egui::Painter, offset: egui::Pos2, _cores: &Cores) {
        if !self.ativo { return; }
        let centro = offset + self.pos.to_vec2();
        let pulso = (self.timer * 3.2).sin() * 0.12 + 0.88;
        let raio = self.raio * pulso;
        let lados = [5usize, 6, 7, 8, 9, 10, 12][self.forma];
        let rotacao = self.timer * (0.35 + self.forma as f32 * 0.07);
        let mut pontos = Vec::with_capacity(lados);
        for i in 0..lados {
            let angulo = rotacao + std::f32::consts::TAU * i as f32 / lados as f32;
            let deformacao = if i % 2 == 0 { 1.0 } else { 0.76 + self.forma as f32 * 0.015 };
            pontos.push(centro + egui::Vec2::angled(angulo) * raio * deformacao);
        }
        // Halo em camadas para dar profundidade e aspecto espectral.
        for (expansao, alpha) in [(7.0_f32, 18), (4.0_f32, 30), (2.0_f32, 48)] {
            let halo = egui::Stroke::new(expansao, egui::Color32::from_rgba_unmultiplied(
                self.cor.r(), self.cor.g(), self.cor.b(), alpha,
            ));
            for i in 0..lados { painter.line_segment([pontos[i], pontos[(i + 1) % lados]], halo); }
        }
        let contorno = egui::Stroke::new(1.8_f32, egui::Color32::from_rgba_unmultiplied(
            self.cor.r(), self.cor.g(), self.cor.b(), 220,
        ));
        for i in 0..lados { painter.line_segment([pontos[i], pontos[(i + 1) % lados]], contorno); }
        painter.circle_filled(centro, raio * 0.22, egui::Color32::from_rgba_unmultiplied(220, 245, 255, 85));
        painter.circle_stroke(centro, raio * 0.48, egui::Stroke::new(1.0_f32,
            egui::Color32::from_rgba_unmultiplied(self.cor.r(), self.cor.g(), self.cor.b(), 125),
        ));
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
}
