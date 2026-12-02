//! # impact.rs
//! Estado central do jogo Impact!: orquestra paddle, bola, tijolos, power-ups e inimigos.

use crate::audio::Beeper;
use crate::ball::Ball;
use crate::bricks::{Bricks, TipoTijolo};
use crate::constants::*;
use crate::inimigos::Inimigos;
use crate::paddle::Paddle;
use crate::powerups::{PowerUp, PowerUps};
use eframe::egui;

pub struct ImpactGame {
    pub pontuacao: i32,
    pub vidas: i32,
    pub nivel: i32,
    pub paddle: Paddle,
    pub bola: Ball,
    pub tijolos: Bricks,
    pub power_ups: PowerUps,
    pub inimigos: Inimigos,
    pub beeper: Beeper,
    pub mensagem: String,
    pub tempo_mensagem: f32,
    pub terminou: bool,
    pub seed: u32,
}

impl ImpactGame {
    pub fn novo() -> Self {
        let mut jogo = Self {
            pontuacao: 0,
            vidas: 3,
            nivel: 1,
            paddle: Paddle::novo(),
            bola: Ball::novo(),
            tijolos: Bricks::novo_nivel_1(),
            power_ups: PowerUps::novo(),
            inimigos: Inimigos::novo_nivel_1(1),
            beeper: Beeper::novo(),
            mensagem: String::new(),
            tempo_mensagem: 0.0,
            terminou: false,
            seed: 12345,
        };
        jogo.mostrar_mensagem(&format!("Nível {}", jogo.nivel), 2.0);
        jogo
    }

    fn random_float(&mut self) -> f32 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 17;
        self.seed ^= self.seed << 5;
        (self.seed as f32) / (u32::MAX as f32)
    }

    fn mostrar_mensagem(&mut self, texto: &str, duracao: f32) {
        self.mensagem = texto.to_string();
        self.tempo_mensagem = duracao;
    }

    pub fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        ctx.request_repaint();

        let dt = ctx.input(|i| i.predicted_dt).clamp(0.0, 1.0 / 30.0);

        if self.tempo_mensagem > 0.0 {
            self.tempo_mensagem = (self.tempo_mensagem - dt).max(0.0);
        }

        if self.terminou {
            return;
        }

        // Atualizar paddle
        self.paddle.atualizar(ctx, dt);

        // Bola presa na paddle ou a jogar
        if self.bola.presa_raquete {
            self.bola.pos = egui::Pos2::new(
                self.paddle.center_x(),
                self.paddle.top() - self.bola.raio - 1.0,
            );
            if ctx.input(|i| i.key_pressed(egui::Key::Space)) {
                self.bola.ativa = true;
                self.bola.presa_raquete = false;
                self.bola.vel = egui::Vec2::new(0.0, -self.bola.velocidade);
                self.beeper.bip_lancar_bola();
            }
        } else if self.bola.ativa {
            self.bola.atualizar(&self.paddle, ctx, 4);

            // Colisão bola vs paddle
            if self.bola.vel.y > 0.0
                && self.bola.bottom() >= self.paddle.top()
                && self.bola.top() <= self.paddle.bottom()
                && self.bola.right() >= self.paddle.left()
                && self.bola.left() <= self.paddle.right()
            {
                self.bola.bounce_off_paddle(&self.paddle);
                self.beeper.bip_colisao_paddle();
            }

            // Colisão bola vs tijolos (detetar primeiro, aplicar depois)
            let mut tijolo_colidiu: Option<(usize, TipoTijolo)> = None;
            for (idx, tijolo) in self.tijolos.bricks.iter().enumerate() {
                if !tijolo.visivel {
                    continue;
                }
                if colisao_circulo_ret(self.bola.pos, self.bola.raio, tijolo.rect) {
                    tijolo_colidiu = Some((idx, tijolo.tipo));
                    break;
                }
            }

            if let Some((idx, tipo)) = tijolo_colidiu {
                // Determinar eixo de ressalto
                let overlap_x = (self.bola.right() - self.tijolos.bricks[idx].rect.left())
                    .min(self.tijolos.bricks[idx].rect.right() - self.bola.left());
                let overlap_y = (self.bola.bottom() - self.tijolos.bricks[idx].rect.top())
                    .min(self.tijolos.bricks[idx].rect.bottom() - self.bola.top());

                if overlap_x < overlap_y {
                    self.bola.vel.x *= -1.0;
                } else {
                    self.bola.vel.y *= -1.0;
                }

                // Aplicar dano ao tijolo
                let mut destruir = false;
                let pontos: i32;
                if self.tijolos.bricks[idx].vida > 1 {
                    self.tijolos.bricks[idx].vida -= 1;
                    pontos = 5;
                } else {
                    destruir = true;
                    pontos = match tipo {
                        TipoTijolo::Normal => 10,
                        TipoTijolo::Duplo => 20,
                        TipoTijolo::Especial => 50,
                        TipoTijolo::Obstaculo => 0,
                    };
                }

                self.beeper.bip_colisao_tijolo();

                if destruir {
                    self.tijolos.bricks[idx].visivel = false;
                    // Soltar power-up de tijolos especiais com probabilidade
                    if tipo == TipoTijolo::Especial || self.random_float() < 0.20 {
                        let pos = self.tijolos.bricks[idx].center();
                        let tipo_pu = match (self.random_float() * 5.0) as i32 {
                            0 => TipoPowerUp::RaqueteLarga,
                            1 => TipoPowerUp::RaquetePequena,
                            2 => TipoPowerUp::VelocidadeLenta,
                            3 => TipoPowerUp::VidaExtra,
                            _ => TipoPowerUp::Multibola,
                        };
                        self.power_ups.items.push(PowerUp::novo(pos, tipo_pu, &mut self.seed));
                        self.beeper.bip_powerup();
                    }
                }

                self.pontuacao += pontos;
            }

            // Colisão bola vs inimigos
            let mut inimigo_colidiu: Option<usize> = None;
            for (idx, inimigo) in self.inimigos.items.iter().enumerate() {
                if inimigo.ativo && inimigo.colide_com_bola(&self.bola) {
                    inimigo_colidiu = Some(idx);
                    break;
                }
            }
            if let Some(idx) = inimigo_colidiu {
                self.bola.vel.y *= -1.0;
                self.pontuacao += 15;
                self.inimigos.items[idx].ativo = false;
                self.beeper.bip_colisao_tijolo();
            }

            // Bola caiu abaixo do ecrã
            if self.bola.top() > ALTURA_JOGO {
                self.vidas -= 1;
                self.beeper.bip_vida_perdida();
                if self.vidas <= 0 {
                    self.vidas = 0;
                    self.terminou = true;
                    self.mostrar_mensagem("Fim de jogo", 2.0);
                    self.beeper.bip_fim_jogo();
                } else {
                    self.bola = Ball::novo();
                }
            }

            // Nível completo
            if self.tijolos.todos_destruidos_ou_indestrutiveis() && self.bola.ativa {
                self.nivel += 1;
                self.tijolos = Bricks::novo_nivel_1();
                self.inimigos = Inimigos::novo_nivel_1(self.nivel);
                self.bola = Ball::novo();
                self.mostrar_mensagem(&format!("Nível {}", self.nivel), 2.0);
                self.beeper.bip_nivel_completo();
            }
        }

        // Atualizar inimigos (passar posiçăo Y da paddle para mergulho do alien)
        self.inimigos.atualizar_todos(dt, self.paddle.top());

        // Inimigo colide com paddle
        let mut inimigo_atingiu_raquete: Option<usize> = None;
        for (idx, inimigo) in self.inimigos.items.iter().enumerate() {
            if inimigo.ativo && inimigo.colide_com_raquete(&self.paddle) {
                inimigo_atingiu_raquete = Some(idx);
                break;
            }
        }
        if let Some(idx) = inimigo_atingiu_raquete {
            let tipo = self.inimigos.items[idx].tipo;
            self.inimigos.items[idx].ativo = false;

            if tipo == TipoInimigo::Bomba {
                // Bomba: atordoa a raquete em vez de tirar vida imediatamente
                self.paddle.atordoar(BOMBA_TEMPO_ATORDOAMENTO);
                self.beeper.bip_vida_perdida();
                self.mostrar_mensagem("RAQUETE ATORDOADA!", 2.0);
            } else {
                // Outros inimigos: tiram vida
                self.vidas = self.vidas.saturating_sub(1);
                self.beeper.bip_vida_perdida();
                if self.vidas <= 0 {
                    self.terminou = true;
                    self.mostrar_mensagem("Fim de jogo", 2.0);
                    self.beeper.bip_fim_jogo();
                } else {
                    self.mostrar_mensagem("Inimigo atingiu a raquete!", 1.5);
                }
            }
        }

        // Atualizar power-ups
        self.power_ups.atualizar_todos(dt);

        // Apanhar power-ups
        if let Some((tipo, _idx)) = self.power_ups.verificar_apanha_todos(&self.paddle) {
            match tipo {
                TipoPowerUp::RaqueteLarga => {
                    self.paddle.set_largura(self.paddle.largura_base * 1.5);
                }
                TipoPowerUp::RaquetePequena => {
                    self.paddle.set_largura(self.paddle.largura_base * 0.6);
                }
                TipoPowerUp::VelocidadeLenta => {
                    self.bola.velocidade = (self.bola.velocidade * 0.75).max(150.0);
                    if self.bola.vel.length() > 0.0 {
                        self.bola.vel = self.bola.vel.normalized() * self.bola.velocidade;
                    }
                }
                TipoPowerUp::VidaExtra => {
                    self.vidas += 1;
                }
                TipoPowerUp::Multibola => {
                    self.bola.velocidade = (self.bola.velocidade * 1.15).min(650.0);
                    if self.bola.vel.length() > 0.0 {
                        self.bola.vel = self.bola.vel.normalized() * self.bola.velocidade;
                    }
                }
            }
            self.beeper.bip_powerup();
            self.mostrar_mensagem(&format!("Power-up: {:?}", tipo), 1.5);
        }

        // Limpar entidades fora do ecrã
        self.power_ups.limpar_fora_ecra();
    }

    pub fn desenhar(&self, ui: &mut egui::Ui, cores: &Cores) {
        let painter = ui.painter();

        // Área disponível completa do painel (preenche a janela)
        let area_disponivel = ui.available_rect_before_wrap();
        let origem = area_disponivel.min;

        // Fundo preto em TODA a janela
        painter.rect_filled(area_disponivel, 0.0, cores.fundo);

        // --- Área de jogo centrada (760x520 lógica) ---
        let jogo_w = LARGURA_JOGO;
        let jogo_h = ALTURA_JOGO;
        let centro_x = origem.x + area_disponivel.width() * 0.5;
        let centro_y = origem.y + area_disponivel.height() * 0.5;
        let campo_min = egui::Pos2::new(centro_x - jogo_w * 0.5, centro_y - jogo_h * 0.5);
        let campo = egui::Rect::from_min_size(campo_min, egui::Vec2::new(jogo_w, jogo_h));

        // Fundo do campo
        painter.rect_filled(campo, 0.0, egui::Color32::from_rgb(0x0A, 0x0A, 0x12));
        painter.rect_stroke(
            campo,
            0.0,
            egui::Stroke::new(1.0_f32, cores.campo_borda),
            egui::StrokeKind::Inside,
        );

        // --- Moldura ranhurada ao redor da área de jogo ---
        painter.rect_stroke(
            campo,
            0.0,
            egui::Stroke::new(2.0_f32, cores.campo_moldura_externa),
            egui::StrokeKind::Inside,
        );

        let ranhura_cor = cores.campo_moldura_interna;
        let espessura = 1.0_f32;
        let offset = 3.0;

        painter.line_segment(
            [
                campo_min + egui::Vec2::new(offset, offset),
                campo_min + egui::Vec2::new(jogo_w - offset, offset),
            ],
            egui::Stroke::new(espessura, ranhura_cor),
        );
        painter.line_segment(
            [
                campo_min + egui::Vec2::new(offset, jogo_h - offset),
                campo_min + egui::Vec2::new(jogo_w - offset, jogo_h - offset),
            ],
            egui::Stroke::new(espessura, ranhura_cor),
        );
        painter.line_segment(
            [
                campo_min + egui::Vec2::new(offset, offset),
                campo_min + egui::Vec2::new(offset, jogo_h - offset),
            ],
            egui::Stroke::new(espessura, ranhura_cor),
        );
        painter.line_segment(
            [
                campo_min + egui::Vec2::new(jogo_w - offset, offset),
                campo_min + egui::Vec2::new(jogo_w - offset, jogo_h - offset),
            ],
            egui::Stroke::new(espessura, ranhura_cor),
        );

        // --- HUD dentro do campo (topo esquerdo) ---
        let hud_x = campo_min.x + 12.0;
        let hud_y = campo_min.y + 10.0;
        painter.text(
            egui::Pos2::new(hud_x, hud_y),
            egui::Align2::LEFT_TOP,
            "IMPACT!",
            egui::FontId::new(18.0, egui::FontFamily::Proportional),
            cores.texto_titulo,
        );
        painter.text(
            egui::Pos2::new(hud_x + 140.0, hud_y),
            egui::Align2::LEFT_TOP,
            format!("PONTUAÇÃO: {}", self.pontuacao),
            egui::FontId::new(14.0, egui::FontFamily::Proportional),
            cores.texto_hud,
        );
        painter.text(
            egui::Pos2::new(hud_x + 300.0, hud_y),
            egui::Align2::LEFT_TOP,
            format!("VIDAS: {}", self.vidas),
            egui::FontId::new(14.0, egui::FontFamily::Proportional),
            cores.texto_hud,
        );
        painter.text(
            egui::Pos2::new(hud_x + 420.0, hud_y),
            egui::Align2::LEFT_TOP,
            format!("NÍVEL: {}", self.nivel),
            egui::FontId::new(14.0, egui::FontFamily::Proportional),
            cores.texto_hud,
        );

        // Tijolos
        self.tijolos.desenhar(&painter, campo_min, cores);

        // Inimigos
        self.inimigos.desenhar_todos(&painter, campo_min, cores);

        // Power-ups
        self.power_ups.desenhar_todos(&painter, campo_min, cores);

        // Paddle
        self.paddle.desenhar(&painter, campo_min, cores);

        // Bola
        self.bola.desenhar(&painter, campo_min, cores);

        // Mensagens flutuantes
        if !self.mensagem.is_empty() && self.tempo_mensagem > 0.0 {
            let alpha = (self.tempo_mensagem.clamp(0.0, 1.0) * 255.0) as u8;
            let cor = egui::Color32::from_rgba_unmultiplied(0xFF, 0xFF, 0xFF, alpha);
            let centro = campo_min + egui::Vec2::new(LARGURA_JOGO * 0.5, ALTURA_JOGO * 0.5);
            painter.text(
                centro,
                egui::Align2::CENTER_CENTER,
                &self.mensagem,
                egui::FontId::new(24.0, egui::FontFamily::Proportional),
                cor,
            );
        }

        if self.bola.presa_raquete && !self.terminou {
            let centro = campo_min + egui::Vec2::new(LARGURA_JOGO * 0.5, ALTURA_JOGO * 0.45);
            painter.text(
                centro,
                egui::Align2::CENTER_CENTER,
                "Prima ESPAÇO para lançar",
                egui::FontId::new(16.0, egui::FontFamily::Proportional),
                egui::Color32::from_rgb(0x9A, 0x99, 0x9E),
            );
        }
    }
}

fn colisao_circulo_ret(centro: egui::Pos2, raio: f32, rect: egui::Rect) -> bool {
    let ponto_mais_proximo = egui::Pos2::new(
        centro.x.clamp(rect.left(), rect.right()),
        centro.y.clamp(rect.top(), rect.bottom()),
    );
    let dist = (centro - ponto_mais_proximo).length();
    dist < raio
}
