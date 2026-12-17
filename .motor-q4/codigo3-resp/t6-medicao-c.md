<!-- modelo: gpt-6-astra -->
¦ #[cfg(test)]
¦ mod testes {
¦ ····use super::*;
¦
¦ ····fn alvo_de_exemplo() -> Alvo {
¦ ········Alvo {
¦ ············endereco: "http://127.0.0.1:8080/v1".to_string(),¦ ············modelo: "zed".to_string(),
¦ ············chave: None,
¦ ······}
¦ ····}
¦
¦ ····// Única chamada dependente do corpus: ajuste aqui se o construtor for outro.
¦ ····fn verificador_qualquer() -> Verificador {
¦ ········Verificador::padrao()
¦ ····}
¦
¦ ····fn tarefa_de_exemplo(sistema: Option<&str>) -> Tarefa {
¦ ········Tarefa {
¦ ············id: "t1".to_string(),
¦ ············categoria: "codigo".to_string(),
¦ ············sistema: sistema.map(|s| s.to_string()),¦ ············pedido: "escreva um bubble sort em rust".to_string(),
¦ ············max_tokens: 128,
¦ ············verificador: verificador_qualquer(),
¦ ······}
¦ ····}
¦
¦ ····#[test]
¦ ····fn contexto_zero_vira_string_vazia() {
¦ ········assert_eq!(contexto_de_agente(0), String::new());
¦ ····}
¦
¦ ····#[test]
¦ ····fn contexto_de_mil_tokens_e_deterministico_e_tem_tamanho_esperado() {
¦ ········let um = contexto_de_agente(1000);
¦ ········let outro = contexto_de_agente(1000);
¦ ········assert_eq!(um, outro);
¦ ········let caracteres = um.chars().count();
¦ ········assert!((3000..=5000).contains(&caracteres), "caracteres demais/de menos: {}", caracteres);
¦ ····}
¦
¦ ····#[test]
¦ ····fn corpo_liga_stream_e_desliga_cache() {
¦ ········let corpo = corpo_do_pedido(&alvo_de_exemplo(), &tarefa_de_exemplo(None), "");
¦ ········assert_eq!(corpo["stream"], serde_json::json!(true));
¦ ········assert_eq!(corpo["stream_options"]["include_usage"], serde_json::json!(true));
¦ ········assert_eq!(corpo["cache_prompt"], serde_json::json!(false));
¦ ········assert_eq!(corpo["temperature"], serde_json::json!(0));
¦ ········assert_eq!(corpo["seed"], serde_json::json!(7));
¦ ········assert_eq!(corpo["max_tokens"], serde_json::json!(128));
¦ ····}
¦
¦ ····#[test]
¦ ····fn corpo_traz_duas_mensagens_com_enchimento_antes_do_sistema() {
¦ ········let enchimento = "linha de enchimento ".repeat(6);
¦ ········let corpo = corpo_do_pedido(&alvo_de_exemplo(), &tarefa_de_exemplo(Some("você é um agente")), &enchimento);
¦ ········let mensagens = corpo["mensagens"].as_array().cloned().unwrap_or_default();
¦ ········assert_eq!(mensagens.len(), 2);
¦ ········let primeira = mensagens[0]["content"].as_str().unwrap_or("");
¦ ········assert_eq!(mensagens[0]["role"], serde_json::json!("system"));
¦ ········let onde_enchimento = primeira.find(&enchimento);
¦ ········let onde_sistema = primeira.find("você é um agente");
¦ ········assert!(onde_enchimento.is_some(), "enchimento ausente do system");
¦ ········assert!(onde_sistema.is_some(), "sistema ausente do system");
¦ ········assert!(onde_enchimento < onde_sistema, "enchimento veio depois do sistema");
¦ ········assert_eq!(mensagens[1]["role"], serde_json::json!("user"));
¦ ········assert_eq!(mensagens[1]["content"], serde_json::json!("escreva um bubble sort em rust"));
¦ ····}
¦
¦ ····#[test]
¦ ····fn enchimento_sozinho_vira_system_sem_duplicar() {
¦ ········let corpo = corpo_do_pedido(&alvo_de_exemplo(), &tarefa_de_exemplo(None), "só enchimento");
¦ ········let mensagens = corpo["mensagens"].as_array().cloned().unwrap_or_default();
¦ ········assert_eq!(mensagens.len(), 2);
¦ ········assert_eq!(mensagens[0]["content"], serde_json::json!("só enchimento"));
¦ ····}
¦ }

— gpt-6-astra via GhostCLI · entrada 1026 / saída 3941 tokens
