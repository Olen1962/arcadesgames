# Visual Library Demo

Projecto mínimo e independente para demonstrar a reutilização de `libs.rs`.

## Objectivo

Este exemplo não depende do Arcade-Games e não inclui áudio, lógica de jogo ou GTK4/gtk-rs. A biblioteca visual é incorporada directamente como módulo local.

## Estrutura

```text
visual-library-demo/
├── Cargo.toml
├── README.md
└── src/
    ├── main.rs
    └── libs.rs
```

## Executar

A partir desta pasta:

```bash
cargo run
```

Para uma compilação optimizada:

```bash
cargo build --release
```

## Reutilizar noutro projecto

1. Copiar `src/libs.rs` para a pasta `src/` do projecto de destino.
2. Declarar no `Cargo.toml` as dependências usadas pela biblioteca:

   ```toml
   eframe = "0.31"
   egui = "0.31"
   ```

3. Declarar o módulo e importar os elementos necessários:

   ```rust
   mod libs;
   use libs::{widgets, AdwAccent, VisualConfig};
   ```

4. Criar a configuração visual, aplicá-la no arranque do eframe e utilizar os componentes de `widgets`.

A cópia de `libs.rs` é autónoma enquanto ficheiro-fonte, mas utiliza as crates `eframe` e `egui`, que têm de ser declaradas pelo projecto consumidor.

## Componentes demonstrados

- Janela e barra superior.
- Configuração visual clara/escura.
- Cores de destaque.
- Clamp e banner.
- Grupo de preferências.
- Switch e selector.
- Botões e linhas de acção.
- Página de estado.

Este exemplo é uma demonstração de integração; a compilação e execução devem ser verificadas no sistema de destino.
