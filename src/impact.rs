//! # impact.rs
//! Estado central do jogo Impact!: orquestra paddle, bolas, tijolos, power-ups e inimigos.
//! Power-ups: M=Multiball, A=Alargamento, D=Bola Destruidora, C=Canhão, V=Vida, S=Velocidade Lenta

use crate::impact_audio::ImpactAudio;
use crate::ball::Ball;
use crate::bricks::{Bricks, TipoTijolo};
use crate::constants::*;
use crate::inimigos::Inimigos;
use crate::paddle::Paddle;
use crate::powerups::{PowerUp, PowerUps};
use eframe::egui;

// -----------------------------------------------------------------------------
// Projétil do canhão
// -----------------------------------------------------------------------------
struct Projetil {
    pos: egui::Pos2,
    vel: egui::Vec2,
    raio: f32,
    ativo: bool,
}

impl Projetil {
    fn novo(pos: egui::Pos2) -> Self {
        Self {
            pos,
            vel: egui::Vec2::new(0.0, -CANHAO_PROJETIL_VELOCIDADE),
            raio: CANHAO_PROJETIL_RAIO,
            ativo: true,
        }
    }

    fn atualizar(&mut self, dt: f32) {
        self.pos += self.vel * dt;
        if self.pos.y < 0.0 {
            self.ativo = false;
        }
    }

    fn desenhar(&self, painter: &egui::Painter, offset: egui::Pos2) {
        if !self.ativo {
            return;
        }
        let centro = offset + self.pos.to_vec2();
        painter.circle_filled(centro, self.raio, egui::Color32::YELLOW);
        painter.circle_stroke(
            centro,
            self.raio,
            egui::Stroke::new(1.0_f32, egui::Color32::WHITE),
        );
    }
}

// -----------------------------------------------------------------------------
// Estado dos poderes persistentes activos
// -----------------------------------------------------------------------------
#[derive(Clone, Copy)]
struct PoderAtivo {
    tipo: TipoPowerUp,
}

// Ação a executar após deteção de colisão bola-tijolo
enum AcaoTijolo {
    Destruir { idx: usize, tipo: TipoTijolo },
    Dano { idx: usize },
}

// -----------------------------------------------------------------------------
// Jogo
// -----------------------------------------------------------------------------
pub struct ImpactGame {
    pub pontuacao: i32,
    pub vidas: i32,
    pub nivel: i32,
    pub paddle: Paddle,
    pub bolas: Vec<Ball>,
    pub tijolos: Bricks,
    pub power_ups: PowerUps,
    pub tokens: u32,
    pub inimigos: Inimigos,
    projeteis: Vec<Projetil>,
    pub audio: ImpactAudio,
    poderes_ativos: Vec<PoderAtivo>,
    powerups_habilitados: Vec<TipoPowerUp>,
    pub terminou: bool,
    pub aguarda_continuar: bool,
    pub pausado: bool,
    pub sair_para_menu: bool,
    pub seed: u32,
    tempo_ultimo_disparo: f32,
    aguarda_limpeza_nivel: bool,
}

impl ImpactGame {
    pub fn novo(powerups_habilitados: Vec<TipoPowerUp>) -> Self {
        let mut bolas = Vec::new();
        bolas.push(Ball::novo());

        let jogo = Self {
            pontuacao: 0,
            vidas: 3,
            nivel: 1,
            paddle: Paddle::novo(),
            bolas,
            tijolos: Bricks::novo_nivel(1),
            power_ups: PowerUps::novo(),
            tokens: 20,
            inimigos: Inimigos::novo_nivel_1(1),
            projeteis: Vec::new(),
            audio: ImpactAudio::novo(),
            poderes_ativos: Vec::new(),
            powerups_habilitados,
            terminou: false,
            aguarda_continuar: false,
            pausado: false,
            sair_para_menu: false,
            seed: 12345,
            tempo_ultimo_disparo: 0.0,
            aguarda_limpeza_nivel: false,
        };
        jogo
    }

    fn random_float(&mut self) -> f32 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 17;
        self.seed ^= self.seed << 5;
        (self.seed as f32) / (u32::MAX as f32)
    }


    fn tem_poder(&self, tipo: TipoPowerUp) -> bool {
        self.poderes_ativos.iter().any(|p| p.tipo == tipo)
    }

    fn ativar_poder(&mut self, tipo: TipoPowerUp) {
        if !self.tem_poder(tipo) {
            self.poderes_ativos.push(PoderAtivo { tipo });
        }
    }

    fn tipo_powerup_aleatorio(&mut self) -> TipoPowerUp {
        const TIPOS: [TipoPowerUp; 9] = [
            TipoPowerUp::VelocidadeLenta, TipoPowerUp::Ima, TipoPowerUp::Multibola,
            TipoPowerUp::RaqueteLarga, TipoPowerUp::Torch, TipoPowerUp::Laser,
            TipoPowerUp::SmartBomb, TipoPowerUp::Missile, TipoPowerUp::ForceField,
        ];
        let indice = ((self.random_float() * TIPOS.len() as f32) as usize)
            .min(TIPOS.len() - 1);
        TIPOS[indice]
    }

    fn powerup_habilitado(&self, tipo: TipoPowerUp) -> bool {
        self.powerups_habilitados.contains(&tipo)
    }

    fn aplicar_power_up(&mut self, tipo: TipoPowerUp) {
        match tipo {
            TipoPowerUp::Multibola => {
                if let Some(bola_base) = self.bolas.first().cloned() {
                    for i in 0..2 {
                        let mut nova = bola_base.clone();
                        nova.pos = egui::Pos2::new(
                            self.paddle.center_x() + (i as f32 * 20.0 - 20.0),
                            self.paddle.top() - nova.raio - 1.0,
                        );
                        nova.ativa = true;
                        nova.presa_raquete = false;
                        let angulo = (i as f32 - 0.5) * 0.8;
                        nova.vel = egui::Vec2::new(angulo.sin(), -angulo.cos()) * nova.velocidade;
                        self.bolas.push(nova);
                    }
                }
            }
            TipoPowerUp::RaqueteLarga => {
                self.poderes_ativos
                    .retain(|p| p.tipo != TipoPowerUp::RaquetePequena);
                self.paddle.set_largura(self.paddle.largura_base * 1.5);
                self.ativar_poder(TipoPowerUp::RaqueteLarga);
            }
            TipoPowerUp::VelocidadeLenta => {
                if !self.tem_poder(TipoPowerUp::VelocidadeLenta) {
                    for bola in self.bolas.iter_mut() {
                        bola.velocidade *= 0.6;
                        if bola.ativa {
                            bola.vel *= 0.6;
                        }
                    }
                    self.ativar_poder(TipoPowerUp::VelocidadeLenta);
                }
            }
            TipoPowerUp::VidaExtra => {
                self.vidas += 1;
            }
            TipoPowerUp::BolaDestruidora => {
                for bola in self.bolas.iter_mut() {
                    bola.raio = BOLA_RAIO * 1.75;
                }
                self.ativar_poder(TipoPowerUp::BolaDestruidora);
            }
            TipoPowerUp::Canhao => {
                self.ativar_poder(TipoPowerUp::Canhao);
            }
            TipoPowerUp::RaquetePequena => {
                self.poderes_ativos
                    .retain(|p| p.tipo != TipoPowerUp::RaqueteLarga);
                self.paddle.set_largura(self.paddle.largura_base * 0.6);
                self.ativar_poder(TipoPowerUp::RaquetePequena);
            }
            TipoPowerUp::Ima => { self.ativar_poder(TipoPowerUp::Ima); }
            TipoPowerUp::Torch => self.ativar_poder(TipoPowerUp::Torch),
            TipoPowerUp::Laser => self.ativar_poder(TipoPowerUp::Laser),
            TipoPowerUp::SmartBomb => {
                for inimigo in self.inimigos.items.iter_mut() { inimigo.ativo = false; }
                self.ativar_poder(TipoPowerUp::SmartBomb);
            }
            TipoPowerUp::Missile => {
                let y = self.paddle.top() + 2.0;
                for deslocamento in [-24.0, 0.0, 24.0] {
                    self.projeteis.push(Projetil::novo(egui::Pos2::new(self.paddle.center_x() + deslocamento, y)));
                }
                self.ativar_poder(TipoPowerUp::Missile);
            }
            TipoPowerUp::ForceField => {
                for bola in self.bolas.iter_mut() { bola.raio = BOLA_RAIO * 1.75; }
                self.ativar_poder(TipoPowerUp::ForceField);
            }
        }
    }

    fn usar_grau(&mut self, grau: usize) {
        let custo = grau as u32;
        if grau == 0 || grau > 9 || self.tokens < custo { return; }
        let tipo = match grau {
            1 => TipoPowerUp::VelocidadeLenta, 2 => TipoPowerUp::Ima,
            3 => TipoPowerUp::Multibola, 4 => TipoPowerUp::RaqueteLarga,
            5 => TipoPowerUp::Torch, 6 => TipoPowerUp::Laser,
            7 => TipoPowerUp::SmartBomb, 8 => TipoPowerUp::Missile,
            9 => TipoPowerUp::ForceField, _ => return,
        };
        if !self.powerup_habilitado(tipo) { return; }
        self.tokens -= custo;
        self.aplicar_power_up(tipo);
        self.audio.bip_powerup();
    }

    pub fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        ctx.request_repaint();

        let dt = ctx.input(|i| i.predicted_dt).clamp(0.0, 1.0 / 30.0);

        // ---------- CONTROLO DE TECLADO ----------
        let input = ctx.input(|i| i.clone());

        // Q = Sair do jogo (voltar ao menu principal)
        if input.key_pressed(egui::Key::Q) {
            self.sair_para_menu = true;
            return;
        }

        // M = Voltar ao menu (mesmo que Q)
        if input.key_pressed(egui::Key::M) {
            self.sair_para_menu = true;
            return;
        }

        // P = Pausar / Despausar
        if input.key_pressed(egui::Key::P) {
            self.pausado = !self.pausado;
        }

         if self.tempo_ultimo_disparo > 0.0 {
            self.tempo_ultimo_disparo = (self.tempo_ultimo_disparo - dt).max(0.0);
        }

        if self.terminou {
            return;
        }

        if self.aguarda_continuar {
            if input.key_pressed(egui::Key::Space) || input.key_pressed(egui::Key::Enter) {
                self.aguarda_continuar = false;
            }
            return;
        }

        // Depois de destruir os tijolos, deixar as cápsulas que já caíam
        // sair completamente do campo antes de preparar o nível seguinte.
        if self.aguarda_limpeza_nivel {
            self.paddle.atualizar(ctx, dt);
            self.power_ups.atualizar_todos(dt);

            while self.power_ups.verificar_apanha_todos(&self.paddle).is_some() {
                self.tokens = self.tokens.saturating_add(1);
                self.pontuacao += 50;
                self.audio.bip_powerup();
            }

            self.power_ups.limpar_fora_ecra();

            if self.power_ups.items.is_empty() {
                self.nivel += 1;
                self.tijolos = Bricks::novo_nivel(self.nivel);
                self.inimigos = Inimigos::novo_nivel_1(self.nivel);
                self.bolas = vec![Ball::novo()];
                self.poderes_ativos.clear();
                self.paddle.set_largura(RAQUETE_LARGURA_BASE);
                self.projeteis.clear();
                self.tempo_ultimo_disparo = 0.0;
                self.aguarda_limpeza_nivel = false;
                self.audio.parar_todos();
                self.audio.bip_nivel_completo();
                self.aguarda_continuar = true;
            }
            return;
        }

        if self.pausado {
            return;
        }

        for (grau, tecla) in [
            (1, egui::Key::Num1), (2, egui::Key::Num2), (3, egui::Key::Num3),
            (4, egui::Key::Num4), (5, egui::Key::Num5), (6, egui::Key::Num6),
            (7, egui::Key::Num7), (8, egui::Key::Num8), (9, egui::Key::Num9),
        ] { if input.key_pressed(tecla) { self.usar_grau(grau); } }


        let canhao_ativo = self.tem_poder(TipoPowerUp::Canhao) || self.tem_poder(TipoPowerUp::Laser);
        let torch_ativo = self.tem_poder(TipoPowerUp::Torch);
        let bola_destruidora_ativa = self.tem_poder(TipoPowerUp::BolaDestruidora)
            || self.tem_poder(TipoPowerUp::ForceField);
        let ima_ativo = self.tem_poder(TipoPowerUp::Ima);

        // ---------- PADDLE ----------
        self.paddle.atualizar(ctx, dt);

        // ---------- DISPARO DUPLO DO CANHÃO ----------
        let espaco_pressionado = ctx.input(|i| i.key_pressed(egui::Key::Space));

        if canhao_ativo && self.tempo_ultimo_disparo <= 0.0 && espaco_pressionado {
            let afastamento = self.paddle.largura_atual() * 0.32;
            let y = self.paddle.top() + 2.0;

            self.projeteis.push(Projetil::novo(egui::Pos2::new(
                self.paddle.center_x() - afastamento,
                y,
            )));
            self.projeteis.push(Projetil::novo(egui::Pos2::new(
                self.paddle.center_x() + afastamento,
                y,
            )));

            self.tempo_ultimo_disparo = CANHAO_TEMPO_RECARGA;
            self.audio.bip_colisao_paddle();
        }

        // ---------- PROJÉTEIS ----------
        for projetil in self.projeteis.iter_mut() {
            if projetil.ativo {
                projetil.atualizar(dt);
            }
        }
        self.projeteis.retain(|p| p.ativo);

        // Colisão projétil vs tijolos (índice-based)
        let mut proj_tijolo: Option<(usize, usize)> = None;
        for (p_idx, projetil) in self.projeteis.iter().enumerate() {
            if !projetil.ativo {
                continue;
            }
            for (t_idx, tijolo) in self.tijolos.bricks.iter().enumerate() {
                if !tijolo.visivel || (tijolo.oculto && !torch_ativo) {
                    continue;
                }
                if colisao_circulo_ret(projetil.pos, projetil.raio, tijolo.rect) {
                    proj_tijolo = Some((p_idx, t_idx));
                    break;
                }
            }
            if proj_tijolo.is_some() {
                break;
            }
        }

        if let Some((p_idx, t_idx)) = proj_tijolo {
            self.projeteis[p_idx].ativo = false;
            self.audio.bip_colisao_tijolo();
            if self.tijolos.bricks[t_idx].vida > 1 {
                self.tijolos.bricks[t_idx].vida -= 1;
                self.pontuacao += 5;
            } else {
                self.tijolos.bricks[t_idx].visivel = false;
                self.pontuacao += match self.tijolos.bricks[t_idx].tipo {
                    TipoTijolo::Normal => 10,
                    TipoTijolo::Duplo => 20,
                    TipoTijolo::Especial => 50,
                    TipoTijolo::Obstaculo => 0,
                };
                if self.random_float() < 0.25 {
                    let pos = self.tijolos.bricks[t_idx].center();
                    let tipo_pu = self.tipo_powerup_aleatorio();
                    self.power_ups
                        .items
                        .push(PowerUp::novo(pos, tipo_pu, &mut self.seed));
                    self.audio.bip_powerup();
                }
            }
        }

        // ---------- BOLAS ----------
        let mut bolas_cairam: Vec<usize> = Vec::new();
        let mut acoes_tijolo: Vec<AcaoTijolo> = Vec::new();
        let mut pontos_ganhos: i32 = 0;
        let mut powerups_soltar: Vec<(egui::Pos2, TipoPowerUp)> = Vec::new();

        for bi in 0..self.bolas.len() {
            // Verificar se ainda existe (pode ter sido removida por outra bola? Não, mas para segurança)
            if bi >= self.bolas.len() {
                break;
            }

            {
                let bola = &self.bolas[bi]; // empréstimo imutável apenas para leitura

                if bola.presa_raquete {
                    continue; // será tratada abaixo com &mut
                }

                if !bola.ativa {
                    continue;
                }
            }

            // Sub-stepping com &mut
            let steps = 4;
            let dt_bola = ctx.input(|i| i.predicted_dt).clamp(0.0, 1.0 / 30.0) / steps as f32;

            for _ in 0..steps {
                let pos_anterior = self.bolas[bi].pos;
                let vel_bola = self.bolas[bi].vel;
                self.bolas[bi].pos += vel_bola * dt_bola;

                let pos_x = self.bolas[bi].pos.x;
                let pos_y = self.bolas[bi].pos.y;
                let raio = self.bolas[bi].raio;
                let vel_x = self.bolas[bi].vel.x;
                let vel_y = self.bolas[bi].vel.y;

                // Paredes
                if pos_x - raio < MARGEM_ESQUERDA {
                    self.bolas[bi].pos.x = MARGEM_ESQUERDA + raio;
                    self.bolas[bi].vel.x = -vel_x;
                }
                if pos_x + raio > LARGURA_JOGO - MARGEM_ESQUERDA {
                    self.bolas[bi].pos.x = LARGURA_JOGO - MARGEM_ESQUERDA - raio;
                    self.bolas[bi].vel.x = -vel_x;
                }
                if pos_y - raio < MARGEM_TOPO {
                    self.bolas[bi].pos.y = MARGEM_TOPO + raio;
                    self.bolas[bi].vel.y = -vel_y;
                }

                // Colisão bola vs paddle (SEMPRE ricocheteia, mesmo com Bola Destruidora)
                let paddle_top = self.paddle.top();
                let paddle_bottom = self.paddle.bottom();
                let paddle_left = self.paddle.left();
                let paddle_right = self.paddle.right();

                if vel_y > 0.0
                    && pos_y + raio >= paddle_top
                    && pos_y - raio <= paddle_bottom
                    && pos_x + raio >= paddle_left
                    && pos_x - raio <= paddle_right
                {
                    // Ricochete imediato na paddle (ângulo varia consoante zona de impacto)
                    if ima_ativo {
                        self.bolas[bi].presa_raquete = true;
                        self.bolas[bi].ativa = false;
                        self.bolas[bi].vel = egui::Vec2::ZERO;
                        self.bolas[bi].offset_ima =
                            (pos_x - self.paddle.center_x()).clamp(
                                -self.paddle.largura_atual() * 0.5 + raio,
                                self.paddle.largura_atual() * 0.5 - raio,
                            );
                        self.bolas[bi].pos.y = paddle_top - raio - 1.0;
                    } else {
                        let relativo = (pos_x - self.paddle.center_x()) / (self.paddle.largura_atual() * 0.5);
                        let relativo = relativo.clamp(-1.0, 1.0);
                        let angulo = relativo * MAX_BOUNCE_ANGLE;
                        let velocidade = self.bolas[bi].vel.length();
                        self.bolas[bi].vel = egui::Vec2::new(angulo.sin(), -angulo.cos()) * velocidade;
                        self.bolas[bi].pos.y = paddle_top - raio - 1.0;
                    }
                    self.audio.bip_colisao_paddle();
                }

                // Colisão bola vs tijolos
                let mut tijolo_hit: Option<usize> = None;
                for (ti, tijolo) in self.tijolos.bricks.iter().enumerate() {
                    if !tijolo.visivel || (tijolo.oculto && !torch_ativo) {
                        continue;
                    }
                    if colisao_circulo_ret(self.bolas[bi].pos, raio, tijolo.rect) {
                        tijolo_hit = Some(ti);
                        break;
                    }
                }

                if let Some(ti) = tijolo_hit {
                    self.audio.bip_colisao_tijolo();
                    let tijolo = &self.tijolos.bricks[ti];

                    if bola_destruidora_ativa {
                        acoes_tijolo.push(AcaoTijolo::Destruir {
                            idx: ti,
                            tipo: tijolo.tipo,
                        });
                    } else {
                        if tijolo.vida > 1 {
                            acoes_tijolo.push(AcaoTijolo::Dano { idx: ti });
                            pontos_ganhos += 5;
                        } else {
                            acoes_tijolo.push(AcaoTijolo::Destruir {
                                idx: ti,
                                tipo: tijolo.tipo,
                            });
                            pontos_ganhos += match tijolo.tipo {
                                TipoTijolo::Normal => 10,
                                TipoTijolo::Duplo => 20,
                                TipoTijolo::Especial => 50,
                                TipoTijolo::Obstaculo => 0,
                            };
                        }

                        // A bola normal ricocheteia; só a bola destruidora atravessa tijolos.
                        let rect = tijolo.rect;
                        let raio = self.bolas[bi].raio;
                        let anterior = pos_anterior;
                        let atual = self.bolas[bi].pos;

                        if anterior.y + raio <= rect.top() {
                            self.bolas[bi].pos.y = rect.top() - raio - 0.1;
                            self.bolas[bi].vel.y = -self.bolas[bi].vel.y.abs();
                        } else if anterior.y - raio >= rect.bottom() {
                            self.bolas[bi].pos.y = rect.bottom() + raio + 0.1;
                            self.bolas[bi].vel.y = self.bolas[bi].vel.y.abs();
                        } else if anterior.x + raio <= rect.left() {
                            self.bolas[bi].pos.x = rect.left() - raio - 0.1;
                            self.bolas[bi].vel.x = -self.bolas[bi].vel.x.abs();
                        } else if anterior.x - raio >= rect.right() {
                            self.bolas[bi].pos.x = rect.right() + raio + 0.1;
                            self.bolas[bi].vel.x = self.bolas[bi].vel.x.abs();
                        } else {
                            let dx = atual.x - rect.center().x;
                            let dy = atual.y - rect.center().y;
                            if dx.abs() > dy.abs() {
                                self.bolas[bi].vel.x = -self.bolas[bi].vel.x;
                            } else {
                                self.bolas[bi].vel.y = -self.bolas[bi].vel.y;
                            }
                        }

                        // Só uma colisão por bola por frame.
                        break;
                    }
                }
            }

            // Colisão bola vs inimigos: cada contacto aplica um desvio imprevisível.
            for inimigo in self.inimigos.items.iter_mut() {
                if inimigo.ativo && inimigo.colide_com_bola(&self.bolas[bi]) {
                    if !bola_destruidora_ativa {
                        let chave = inimigo.pos.x.to_bits()
                            ^ inimigo.pos.y.to_bits().rotate_left(11)
                            ^ (bi as u32).wrapping_mul(0x85EBCA6B);
                        let fracao = (chave % 10000) as f32 / 10000.0;
                        let angulo = fracao * std::f32::consts::TAU;
                        let velocidade = self.bolas[bi].vel.length().max(BOLA_VELOCIDADE_BASE * 0.65);
                        self.bolas[bi].vel = egui::Vec2::angled(angulo) * velocidade;
                        // Evitar trajectórias quase horizontais que tornam a partida interminável.
                        if self.bolas[bi].vel.y.abs() < velocidade * 0.28 {
                            let sinal_y = if self.bolas[bi].vel.y < 0.0 { -1.0 } else { 1.0 };
                            self.bolas[bi].vel.y = velocidade * 0.28 * sinal_y;
                        }
                    }
                    self.pontuacao += 15;
                    inimigo.ativo = false;
                    self.audio.bip_colisao_tijolo();
                }
            }

            // Bola caiu
            if self.bolas[bi].top() > ALTURA_JOGO {
                bolas_cairam.push(bi);
            }
        }

        // Processar bolas presas na raquete (fora do loop acima para evitar borrow)
        for bi in 0..self.bolas.len() {
            if self.bolas[bi].presa_raquete {
                // Com o íman, as setas CIMA/BAIXO deslocam a bola sobre a nave
                // para escolher o ângulo de lançamento.
                if ima_ativo {
                    let direcao = if input.key_down(egui::Key::ArrowUp) {
                        1.0
                    } else if input.key_down(egui::Key::ArrowDown) {
                        -1.0
                    } else {
                        0.0
                    };
                    let limite = (self.paddle.largura_atual() * 0.5
                        - self.bolas[bi].raio).max(0.0);
                    self.bolas[bi].offset_ima = (self.bolas[bi].offset_ima
                        + direcao * RAQUETE_VELOCIDADE * dt * 0.65)
                        .clamp(-limite, limite);
                } else {
                    self.bolas[bi].offset_ima = 0.0;
                }
                self.bolas[bi].pos.x =
                    self.paddle.center_x() + self.bolas[bi].offset_ima;
                self.bolas[bi].pos.y =
                    self.paddle.top() - self.bolas[bi].raio - 1.0;

                if espaco_pressionado {
                    let relativo = (self.bolas[bi].pos.x - self.paddle.center_x())
                        / (self.paddle.largura_atual() * 0.5);
                    let angulo = relativo.clamp(-1.0, 1.0) * MAX_BOUNCE_ANGLE;
                    self.bolas[bi].ativa = true;
                    self.bolas[bi].presa_raquete = false;
                    self.bolas[bi].vel = egui::Vec2::new(
                        angulo.sin(),
                        -angulo.cos(),
                    ) * self.bolas[bi].velocidade;
                    self.audio.bip_lancar_bola();
                }
            }
        }

        // Aplicar ações dos tijolos
        for acao in acoes_tijolo {
            match acao {
                AcaoTijolo::Destruir { idx, tipo } => {
                    self.tijolos.bricks[idx].visivel = false;
                    self.pontuacao += match tipo {
                        TipoTijolo::Normal => 10,
                        TipoTijolo::Duplo => 20,
                        TipoTijolo::Especial => 50,
                        TipoTijolo::Obstaculo => 0,
                    };
                    self.audio.bip_colisao_tijolo();
                    if self.random_float() < 0.25 {
                        let pos = self.tijolos.bricks[idx].center();
                        let tipo_pu = self.tipo_powerup_aleatorio();
                        powerups_soltar.push((pos, tipo_pu));
                        self.audio.bip_powerup();
                    }
                }
                AcaoTijolo::Dano { idx } => {
                    self.tijolos.bricks[idx].vida -= 1;
                    self.audio.bip_colisao_tijolo();
                }
            }
        }
        self.pontuacao += pontos_ganhos;

        // Soltar power-ups
        for (pos, tipo_pu) in powerups_soltar {
            self.power_ups
                .items
                .push(PowerUp::novo(pos, tipo_pu, &mut self.seed));
        }

        // Remover bolas que caíram
        for bi in bolas_cairam.iter().rev() {
            self.bolas.remove(*bi);
        }

        // Se não sobrou nenhuma bola, perder vida
        if self.bolas.is_empty() {
            self.vidas -= 1;
            self.audio.bip_vida_perdida();
            // Resetar todos os poderes temporários ao perder uma vida
            self.poderes_ativos.clear();
            self.paddle.set_largura(RAQUETE_LARGURA_BASE);
            if self.vidas <= 0 {
                self.vidas = 0;
                self.terminou = true;
                self.audio.bip_fim_jogo();
            } else {
                self.bolas.push(Ball::novo());
            }
        }

        // ---------- INIMIGOS ----------
        self.inimigos.atualizar_todos(dt, self.paddle.top());

        let mut inimigo_idx: Option<usize> = None;
        for (idx, inimigo) in self.inimigos.items.iter().enumerate() {
            if inimigo.ativo && inimigo.colide_com_raquete(&self.paddle) {
                inimigo_idx = Some(idx);
                break;
            }
        }
        if let Some(idx) = inimigo_idx {
            let tipo = self.inimigos.items[idx].tipo;
            self.inimigos.items[idx].ativo = false;

            if tipo == TipoInimigo::Bomba {
                self.paddle.atordoar(BOMBA_TEMPO_ATORDOAMENTO);
                self.audio.bip_vida_perdida();
            } else {
                self.vidas = self.vidas.saturating_sub(1);
                self.audio.bip_vida_perdida();
                if self.vidas <= 0 {
                    self.terminou = true;
                    self.audio.bip_fim_jogo();
                }
            }
        }

        // ---------- POWER-UPS ----------
        self.power_ups.atualizar_todos(dt);

        if self.power_ups.verificar_apanha_todos(&self.paddle).is_some() {
            self.tokens = self.tokens.saturating_add(1);
            self.pontuacao += 50;
            self.audio.bip_powerup();
        }

        // ---------- INÍCIO DA LIMPEZA ENTRE NÍVEIS ----------
        if self.tijolos.todos_destruidos_ou_indestrutiveis() {
            self.aguarda_limpeza_nivel = true;
            self.bolas.clear();
            self.inimigos.items.clear();
            self.projeteis.clear();
            self.poderes_ativos.clear();
            self.paddle.set_largura(RAQUETE_LARGURA_BASE);
        }

        self.power_ups.limpar_fora_ecra();
    }

    pub fn desenhar(&self, ui: &mut egui::Ui, cores: &Cores) {
        let painter = ui.painter();

        let area_disponivel = ui.available_rect_before_wrap();
        let origem = area_disponivel.min;

        painter.rect_filled(area_disponivel, 0.0, cores.fundo);

        let jogo_w = LARGURA_JOGO;
        let jogo_h = ALTURA_JOGO;
        let centro_x = origem.x + area_disponivel.width() * 0.5;
        let centro_y = origem.y + area_disponivel.height() * 0.5;
        let largura_painel = 72.0;
        let intervalo_painel = 12.0;
        let largura_completa = jogo_w + intervalo_painel + largura_painel;
        let campo_min = egui::Pos2::new(centro_x - largura_completa * 0.5, centro_y - jogo_h * 0.5);
        let campo = egui::Rect::from_min_size(campo_min, egui::Vec2::new(jogo_w, jogo_h));

        // Moldura ranhurada
        painter.rect_stroke(
            campo,
            0.0,
            egui::Stroke::new(2.0_f32, cores.campo_moldura_externa),
            egui::StrokeKind::Inside,
        );

        let ranhura_cor = cores.campo_moldura_interna;
        let espessura = 1.0_f32;
        let offset_moldura = 3.0;

        painter.line_segment(
            [
                campo_min + egui::Vec2::new(offset_moldura, offset_moldura),
                campo_min + egui::Vec2::new(jogo_w - offset_moldura, offset_moldura),
            ],
            egui::Stroke::new(espessura, ranhura_cor),
        );
        painter.line_segment(
            [
                campo_min + egui::Vec2::new(offset_moldura, jogo_h - offset_moldura),
                campo_min + egui::Vec2::new(jogo_w - offset_moldura, jogo_h - offset_moldura),
            ],
            egui::Stroke::new(espessura, ranhura_cor),
        );
        painter.line_segment(
            [
                campo_min + egui::Vec2::new(offset_moldura, offset_moldura),
                campo_min + egui::Vec2::new(offset_moldura, jogo_h - offset_moldura),
            ],
            egui::Stroke::new(espessura, ranhura_cor),
        );
        painter.line_segment(
            [
                campo_min + egui::Vec2::new(jogo_w - offset_moldura, offset_moldura),
                campo_min + egui::Vec2::new(jogo_w - offset_moldura, jogo_h - offset_moldura),
            ],
            egui::Stroke::new(espessura, ranhura_cor),
        );

        painter.rect_filled(campo, 0.0, egui::Color32::from_rgb(0x0A, 0x0A, 0x12));
        painter.rect_stroke(
            campo,
            0.0,
            egui::Stroke::new(1.0_f32, cores.campo_borda),
            egui::StrokeKind::Inside,
        );

        // --- HUD (ACIMA da área de jogo) ---
        let campo_centro_x = campo.center().x;

        // Título "IMPACT!" centrado com efeito neon multicolorido (ciclo de 7 cores ZX Spectrum)
        let titulo = "IMPACT!";
        let titulo_cores = [
            egui::Color32::from_rgb(0xFF, 0x00, 0x00), // Vermelho
            egui::Color32::from_rgb(0xFF, 0x80, 0x00), // Laranja
            egui::Color32::from_rgb(0xFF, 0xFF, 0x00), // Amarelo
            egui::Color32::from_rgb(0x00, 0xFF, 0x00), // Verde
            egui::Color32::from_rgb(0x00, 0xFF, 0xFF), // Ciano
            egui::Color32::from_rgb(0x00, 0x00, 0xFF), // Azul
            egui::Color32::from_rgb(0xFF, 0x00, 0xFF), // Magenta
        ];
        let letra_tam = 26.0;
        let largura_total = titulo.len() as f32 * letra_tam * 0.6;
        let titulo_x = campo_centro_x - largura_total * 0.5;
        let titulo_y = origem.y + HUD_Y;

        for (i, c) in titulo.chars().enumerate() {
            let cor = titulo_cores[i % titulo_cores.len()];
            // Sombra/glow neon
            painter.text(
                egui::Pos2::new(titulo_x + i as f32 * letra_tam * 0.6 + 1.0, titulo_y + 1.0),
                egui::Align2::LEFT_TOP,
                c.to_string(),
                egui::FontId::new(letra_tam, egui::FontFamily::Proportional),
                egui::Color32::from_rgba_unmultiplied(0, 0, 0, 120),
            );
            // Letra principal
            painter.text(
                egui::Pos2::new(titulo_x + i as f32 * letra_tam * 0.6, titulo_y),
                egui::Align2::LEFT_TOP,
                c.to_string(),
                egui::FontId::new(letra_tam, egui::FontFamily::Proportional),
                cor,
            );
        }

        // Estatísticas distribuídas uniformemente pela largura total do campo.
        // Etiquetas a verde e valores a amarelo brilhante.
        let info_y = titulo_y + 34.0;
        let stats = [
            ("PONTUAÇÃO:", self.pontuacao.to_string()),
            ("VIDAS:", self.vidas.to_string()),
            ("NÍVEL:", self.nivel.to_string()),
            ("TOKENS:", self.tokens.to_string()),
        ];
        let cor_etiqueta = egui::Color32::from_rgb(0x00, 0xFF, 0x66);
        let cor_valor = egui::Color32::from_rgb(0xFF, 0xFF, 0x00);
        let fonte_stats = egui::FontId::new(16.0, egui::FontFamily::Proportional);
        let espacamento_texto = 7.0;

        for (i, (etiqueta, valor)) in stats.iter().enumerate() {
            // O centro de cada indicador fica a um terço, dois terços e três terços
            // da largura do campo, mantendo margens simétricas.
            let centro = campo_min.x + jogo_w * (i as f32 + 0.5) / stats.len() as f32;
            let galley_etiqueta =
                painter.layout_no_wrap((*etiqueta).to_string(), fonte_stats.clone(), cor_etiqueta);
            let galley_valor =
                painter.layout_no_wrap(valor.clone(), fonte_stats.clone(), cor_valor);
            let largura_total =
                galley_etiqueta.size().x + espacamento_texto + galley_valor.size().x;
            let inicio_x = centro - largura_total * 0.5;

            // Sombra discreta para reforçar a leitura sobre o fundo escuro.
            painter.galley(
                egui::Pos2::new(inicio_x + 1.0, info_y + 1.0),
                galley_etiqueta.clone(),
                egui::Color32::from_rgb(0x00, 0x40, 0x00),
            );
            painter.galley(
                egui::Pos2::new(
                    inicio_x + galley_etiqueta.size().x + espacamento_texto + 1.0,
                    info_y + 1.0,
                ),
                galley_valor.clone(),
                egui::Color32::from_rgb(0x40, 0x40, 0x00),
            );

            painter.galley(
                egui::Pos2::new(inicio_x, info_y),
                galley_etiqueta.clone(),
                cor_etiqueta,
            );
            painter.galley(
                egui::Pos2::new(
                    inicio_x + galley_etiqueta.size().x + espacamento_texto,
                    info_y,
                ),
                galley_valor,
                cor_valor,
            );
        }

        // Evolução dos poderes: painel exterior à direita do campo.
        let graus = [
            (TipoPowerUp::VelocidadeLenta, "◷", "LENTO"),
            (TipoPowerUp::Ima, "∩", "ÍMAN"),
            (TipoPowerUp::Multibola, "●●", "3 BOLAS"),
            (TipoPowerUp::RaqueteLarga, "↔", "RAQUETE"),
            (TipoPowerUp::Torch, "✦", "FOGO"),
            (TipoPowerUp::Laser, "ϟ", "LASER"),
            (TipoPowerUp::SmartBomb, "✹", "BOMBA"),
            (TipoPowerUp::Missile, "➤", "MÍSSIL"),
            (TipoPowerUp::ForceField, "◉", "ESCUDO"),
        ];
        let painel_x = campo.right() + intervalo_painel;
        let painel_topo = campo.top() + 42.0;
        painter.text(
            egui::Pos2::new(painel_x + largura_painel * 0.5, painel_topo - 24.0),
            egui::Align2::CENTER_CENTER,
            "PODERES",
            egui::FontId::new(11.0, egui::FontFamily::Proportional),
            egui::Color32::from_rgb(0x9A, 0x99, 0x9E),
        );

        for (idx, (tipo, icone, nome)) in graus.iter().enumerate() {
            let grau = idx as u32 + 1;
            let disponivel = self.tokens >= grau && self.powerup_habilitado(*tipo);
            let y = painel_topo + idx as f32 * 48.0;
            let rect = egui::Rect::from_min_size(
                egui::Pos2::new(painel_x + 8.0, y),
                egui::Vec2::new(56.0, 40.0),
            );
            let cor = match tipo {
                TipoPowerUp::VelocidadeLenta => egui::Color32::from_rgb(0x78, 0xAE, 0xED),
                TipoPowerUp::Ima => egui::Color32::from_rgb(0x00, 0xD9, 0xFF),
                TipoPowerUp::Multibola => egui::Color32::from_rgb(0xFF, 0xE4, 0x5C),
                TipoPowerUp::RaqueteLarga => egui::Color32::from_rgb(0x2E, 0xC2, 0x7E),
                TipoPowerUp::Torch => egui::Color32::YELLOW,
                TipoPowerUp::Laser => egui::Color32::LIGHT_RED,
                TipoPowerUp::SmartBomb => egui::Color32::from_rgb(0xFF, 0x80, 0x00),
                TipoPowerUp::Missile => egui::Color32::from_rgb(0xFF, 0xA0, 0x30),
                TipoPowerUp::ForceField => egui::Color32::LIGHT_BLUE,
                _ => egui::Color32::WHITE,
            };
            let fundo = if disponivel {
                cor.linear_multiply(0.28)
            } else {
                egui::Color32::from_rgb(0x30, 0x30, 0x39)
            };
            painter.rect_filled(rect, 5.0, fundo);
            painter.rect_stroke(
                rect, 5.0,
                egui::Stroke::new(1.2_f32, if disponivel { cor } else { egui::Color32::from_gray(75) }),
                egui::StrokeKind::Inside,
            );
            painter.text(
                egui::Pos2::new(rect.left() + 4.0, rect.top() + 2.0),
                egui::Align2::LEFT_TOP,
                grau.to_string(),
                egui::FontId::new(10.0, egui::FontFamily::Monospace),
                egui::Color32::WHITE,
            );
            painter.text(
                egui::Pos2::new(rect.center().x, rect.top() + 17.0),
                egui::Align2::CENTER_CENTER,
                *icone,
                egui::FontId::new(22.0, egui::FontFamily::Proportional),
                if disponivel { cor } else { egui::Color32::from_gray(105) },
            );
            painter.text(
                egui::Pos2::new(rect.center().x, rect.bottom() - 5.0),
                egui::Align2::CENTER_BOTTOM,
                *nome,
                egui::FontId::new(7.5, egui::FontFamily::Proportional),
                if disponivel { egui::Color32::WHITE } else { egui::Color32::from_gray(110) },
            );
        }

        // Indicadores de power-ups ativos (topo direito)
        let canhao_ativo = self.tem_poder(TipoPowerUp::Canhao) || self.tem_poder(TipoPowerUp::Laser);
        let mut indicador_x = campo_min.x + jogo_w - 10.0;
        for poder in self.poderes_ativos.iter() {
            let letra = match poder.tipo {
                TipoPowerUp::Multibola => 'M',
                TipoPowerUp::RaqueteLarga => 'A',
                TipoPowerUp::VelocidadeLenta => 'S',
                TipoPowerUp::VidaExtra => 'V',
                TipoPowerUp::BolaDestruidora => 'D',
                TipoPowerUp::Canhao => 'C',
                TipoPowerUp::RaquetePequena => 'R',
                TipoPowerUp::Ima => 'I',
                TipoPowerUp::Torch => 'T', TipoPowerUp::Laser => 'L',
                TipoPowerUp::SmartBomb => 'B', TipoPowerUp::Missile => 'R',
                TipoPowerUp::ForceField => 'F',
            };
            let cor = match poder.tipo {
                TipoPowerUp::Multibola => egui::Color32::from_rgb(0xFF, 0xE4, 0x5C),
                TipoPowerUp::RaqueteLarga => egui::Color32::from_rgb(0x2E, 0xC2, 0x7E),
                TipoPowerUp::VelocidadeLenta => egui::Color32::from_rgb(0x78, 0xAE, 0xED),
                TipoPowerUp::VidaExtra => egui::Color32::from_rgb(0xF6, 0x61, 0x51),
                TipoPowerUp::BolaDestruidora => egui::Color32::from_rgb(0xE0, 0x1B, 0x24),
                TipoPowerUp::Canhao => egui::Color32::from_rgb(0xFF, 0xD7, 0x00),
                TipoPowerUp::RaquetePequena => egui::Color32::from_rgb(0xD5, 0x61, 0x99),
                TipoPowerUp::Ima => egui::Color32::from_rgb(0x00, 0xD9, 0xFF),
                TipoPowerUp::Torch => egui::Color32::YELLOW,
                TipoPowerUp::Laser => egui::Color32::LIGHT_RED,
                TipoPowerUp::SmartBomb => egui::Color32::from_rgb(0xFF, 0x80, 0x00),
                TipoPowerUp::Missile => egui::Color32::from_rgb(0xFF, 0xA0, 0x30),
                TipoPowerUp::ForceField => egui::Color32::LIGHT_BLUE,
            };

            let w_ind = 24.0;
            let h_ind = 18.0;
            let rect_ind = egui::Rect::from_min_size(
                egui::Pos2::new(indicador_x - w_ind, HUD_Y),
                egui::Vec2::new(w_ind, h_ind),
            );
            painter.rect_filled(rect_ind, 4.0, cor.linear_multiply(0.4));
            painter.rect_stroke(
                rect_ind,
                4.0,
                egui::Stroke::new(1.0_f32, cor),
                egui::StrokeKind::Inside,
            );

            let galley = painter.layout_no_wrap(
                letra.to_string(),
                egui::FontId::new(12.0, egui::FontFamily::Proportional),
                egui::Color32::BLACK,
            );
            let tamanho = galley.size();
            painter.galley(
                egui::Pos2::new(
                    rect_ind.center().x - tamanho.x * 0.5,
                    rect_ind.center().y - tamanho.y * 0.5 + 1.0,
                ),
                galley,
                egui::Color32::BLACK,
            );

            indicador_x -= 30.0;
        }

        // Tijolos
        self.tijolos.desenhar(&painter, campo_min, cores, self.tem_poder(TipoPowerUp::Torch));

        // Inimigos
        self.inimigos.desenhar_todos(&painter, campo_min, cores);

        // Power-ups no ar
        self.power_ups.desenhar_todos(&painter, campo_min);

        // Projéteis do canhão
        for projetil in self.projeteis.iter() {
            projetil.desenhar(&painter, campo_min);
        }

        // Paddle
        self.paddle.desenhar(&painter, campo_min, cores);

        // Bolas (múltiplas)
        for bola in self.bolas.iter() {
            bola.desenhar(&painter, campo_min, cores);
        }

        // Instrução discreta enquanto a bola aguarda lançamento.
        if self.bolas.iter().any(|b| b.presa_raquete) && !self.terminou {
            let instrucao = if canhao_ativo {
                "ESPAÇO: lançar bola / disparar canhão"
            } else {
                "ESPAÇO: lançar bola"
            };
            let centro = campo_min + egui::Vec2::new(LARGURA_JOGO * 0.5, ALTURA_JOGO * 0.45);
            painter.text(
                centro,
                egui::Align2::CENTER_CENTER,
                instrucao,
                egui::FontId::new(16.0, egui::FontFamily::Proportional),
                egui::Color32::from_rgb(0x9A, 0x99, 0x9E),
            );
        }

        if self.aguarda_continuar {
            painter.rect_filled(
                campo,
                0.0,
                egui::Color32::from_rgba_unmultiplied(0, 0, 0, 205),
            );
            painter.text(
                campo.center() - egui::Vec2::new(0.0, 45.0),
                egui::Align2::CENTER_CENTER,
                format!("NÍVEL {}", self.nivel),
                egui::FontId::new(68.0, egui::FontFamily::Proportional),
                egui::Color32::from_rgb(0xFF, 0xE4, 0x45),
            );
            painter.text(
                campo.center() + egui::Vec2::new(0.0, 42.0),
                egui::Align2::CENTER_CENTER,
                "PRIMA ESPAÇO OU ENTER PARA CONTINUAR",
                egui::FontId::new(19.0, egui::FontFamily::Proportional),
                egui::Color32::WHITE,
            );
        }

        if self.terminou {
            painter.rect_filled(
                campo,
                0.0,
                egui::Color32::from_rgba_unmultiplied(0, 0, 0, 225),
            );
            painter.text(
                campo.center() - egui::Vec2::new(0.0, 95.0),
                egui::Align2::CENTER_CENTER,
                "GAME OVER",
                egui::FontId::new(62.0, egui::FontFamily::Monospace),
                egui::Color32::from_rgb(0xFF, 0x35, 0x35),
            );
            let opcoes = [
                ("J", "JOGAR NOVAMENTE"),
                ("M", "VOLTAR AO MENU"),
                ("Q", "SAIR"),
            ];
            for (indice, (tecla, descricao)) in opcoes.iter().enumerate() {
                let y = campo.center().y - 10.0 + indice as f32 * 42.0;
                painter.text(
                    egui::Pos2::new(campo.center().x - 145.0, y),
                    egui::Align2::CENTER_CENTER,
                    *tecla,
                    egui::FontId::new(27.0, egui::FontFamily::Monospace),
                    egui::Color32::from_rgb(0xFF, 0xE4, 0x45),
                );
                painter.text(
                    egui::Pos2::new(campo.center().x + 25.0, y),
                    egui::Align2::CENTER_CENTER,
                    *descricao,
                    egui::FontId::new(22.0, egui::FontFamily::Monospace),
                    egui::Color32::WHITE,
                );
            }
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
