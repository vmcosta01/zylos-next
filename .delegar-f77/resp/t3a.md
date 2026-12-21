¦ === BUSCAR/TROCAR crates/zylos-agente/src/roteador.rs ===
¦ <<<BUSCAR
¦ use std::collections::HashMap;
¦ use std::sync::atomic::{AtomicUsize, Ordering};
¦ use std::sync::{Arc, LazyLock, Mutex};
¦ use std::time::{Duration, Instant};
¦ ===
¦ use std::collections::HashMap;
¦ use std::sync::atomic::{AtomicUsize, Ordering};
¦ use std::sync::{Arc, LazyLock, Mutex};
¦ use std::time::{Duration, Instant};
¦
¦ use zylos_decisor::sombra;
¦ use zylos_decisor::{Caso, Opcao as OpcaoDecisor, Ponto};
¦ >>>TROCAR
¦ === BUSCAR/TROCAR crates/zylos-agente/src/roteador.rs ===¦ <<<BUSCAR
¦ /// A ordem em que tentar os modelos nesta volta.
¦ pub fn ordem(&self, mensagens: &[Mensagem]) -> Vec<usize> {
¦ let mut idx: Vec<usize> = (0..self.opcoes.len()).collect();¦ ===
¦ /// A ordem em que tentar os modelos nesta volta.
¦ pub fn ordem(&self, mensagens: &[Mensagem]) -> Vec<usize> {
¦ let mut idx: Vec<usize> = (0..self.opcoes.len()).collect();
¦ let politica = self.politica;
¦   let leve = volta_leve(mensagens);
¦ let ids: Vec<String> = self
¦  .opcoes
¦ .iter()
¦  .enumerate()
¦ .map(|(i, o)| {
¦  let id = format!("{}/{}", o.cerebro.provedor(), o.cerebro.modelo());
¦      if ids_ja_usados(&self.opcoes, i).contains(&id) {
¦ format!("{id}#{i}")
¦ } else {
¦ id
¦ }
¦ })
¦  .collect();
¦ let _ = (politica, leve, ids);
¦ >>>TROCAR

— gpt-6-astra via GhostCLI · entrada 21344 / saída 443 tokens