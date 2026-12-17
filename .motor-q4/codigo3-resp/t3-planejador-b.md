<!-- modelo: gpt-6-astra -->
¦ #[cfg(test)]
¦ mod testes {
¦ ····use super::*;
¦
¦ ····fn modelo(bits: f64, camadas_kv: Option<u32>) -> Modelo {
¦ ········Modelo { nome: "zebra-35b".to_string(), parametros_totais_b: 35.0, parametros_ativos_b: 3.0, bits_por_peso: bits, camadas: 48, cabecas_kv: 8, dimensao_cabeca: 128, camadas_com_kv: camadas_kv }
¦ ····}
¦
¦ ····fn maquina(ram_livre_gb: f64, vram_gb: f64, gpu_ligada: bool) -> Maquina {
¦ ········Maquina { ram_total_gb: 32.0, ram_livre_gb, banda_ram_gb_s: 40.0, vram_gb, gpu_ligada }
¦ ····}
¦
¦ ····fn pedido() -> Pedido {
¦ ········Pedido { contexto_tokens: 4096, bits_kv: 8.0 }
¦ ····}
¦
¦ ····fn quase(a: f64, b: f64) -> bool {
¦ ········(a - b).abs() < 1e-6
¦ ····}
¦
¦ ····#[test]¦ ····fn testa_4_5_bits_com_26_gb_livres() {
¦ ········let p = planejar(&modelo(4.5, None), &maquina(26.0, 0.0, false), &pedido());
¦ ········assert!(quase(p.pesos_gb, 35.0 * 4.5 / 8.0));
¦ ········assert!(quase(p.kv_gb, 2.0 * 48.0 * 8.0 * 128.0 * 4096.0 / 1e9));
¦ ········assert!(quase(p.folga_gb, 1.5));
¦ ········assert!(quase(p.total_gb, p.pesos_gb + p.kv_gb + 1.5));
¦ ········assert_eq!(p.veredito, Veredito::Cabe);
¦ ········assert!(p.motivo.contains("GB"));
¦ ····}
¦
¦ ····#[test]
¦ ····fn teto_usa_ativos_e_melhora_com_menos_bits() {
¦ ········let m = maquina(26.0, 0.0, false);
¦ ········let a = planejar(&modelo(4.5, None), &m, &pedido());
¦ ········let b = planejar(&modelo(2.5, None), &m, &pedido());
¦ ········assert!(a.teto_tok_s > 0.0);
¦ ········assert!(quase(a.teto_tok_s, 40.0 / (3.0 * 4.5 / 8.0)));¦ ········assert!(quase(b.pesos_gb, 35.0 * 2.5 / 8.0));
¦ ········assert!(b.teto_tok_s > a.teto_tok_s);
¦ ········assert_eq!(b.veredito, Veredito::Cabe);
¦ ····}
¦
¦ ····#[test]
¦ ····fn testa_16_gb_livres_nao_cabe() {
¦ ········let p = planejar(&modelo(4.5, None), &maquina(16.0, 0.0, false), &pedido());
¦ ········assert_eq!(p.veredito, Veredito::NaoCabe);
¦ ········assert!(!p.motivo.is_empty());
¦ ····}
¦
¦ ····#[test]
¦ ····fn gpu_desligada_ignora_vram() {
¦ ········let p = planejar(&modelo(4.5, None), &maquina(4.0, 24.0, false), &pedido());
¦ ········assert_eq!(p.veredito, Veredito::NaoCabe);¦ ········let q = planejar(&modelo(4.5, None), &maquina(4.0, 24.0, true), &pedido());
¦ ········assert_eq!(q.veredito, Veredito::Cabe);
¦ ····}
¦
¦ ····#[test]
¦ ····fn kv_hibrido_fica_menor() {
¦ ········let m = maquina(26.0, 0.0, false);
¦ ········let cheio = planejar(&modelo(4.5, None), &m, &pedido());
¦ ········let hibrido = planejar(&modelo(4.5, Some(24)), &m, &pedido());
¦ ········assert!(hibrido.kv_gb < cheio.kv_gb);
¦ ········assert!(quase(hibrido.kv_gb, 0.5 * cheio.kv_gb));
¦ ····}
¦
¦ ····#[test]
¦ ····fn bits_que_cabem_escolhe_o_maior() {
¦ ········let opcoes = [8.0, 4.5, 2.5, 1.5];
¦ ········let r = bits_que_cabem(&modelo(4.5, None), &maquina(16.0, 0.0, false), &pedido(), &opcoes);¦ ········assert_eq!(r, Some(2.5));
¦ ····}
¦
¦ ····#[test]¦ ····fn bits_que_cabem_da_none_quando_nada_cabe() {
¦ ········let r = bits_que_cabem(&modelo(4.5, None), &maquina(16.0, 0.0, false), &pedido(), &[8.0, 6.0]);
¦ ········assert_eq!(r, None);
¦ ····}
¦ }

— gpt-6-astra via GhostCLI · entrada 1501 / saída 6763 tokens
