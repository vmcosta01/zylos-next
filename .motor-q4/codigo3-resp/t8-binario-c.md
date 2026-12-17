<!-- modelo: claude-sonnet-5-5 -->
¦ /// Ponto de entrada da bancada: escolhe o subcomando e sai com código 1 em erro.
¦ #[tokio::main]¦ async fn main() {
¦ ····let·cli·=·Cli::parse();
¦ ····let·resultado·=·match·cli.comando·{
¦ ········Comando::Medir(m)·=>·cmd_medir(&m).await,
¦ ········Comando::Resumir(r)·=>·cmd_resumir(&r.entrada),
¦ ········Comando::Comparar(c)·=>·cmd_comparar(&c.a,·&c.b),
¦ ········Comando::Planejar(p)·=>·cmd_planejar(&p.modelo_json,·&p.maquina_json,·p.contexto,·p.bits_kv),
¦ ····};
¦ ····if·let·Err(mensagem)·=·resultado·{
¦ ········eprintln!("erro:·{mensagem}");
¦ ········std::process::exit(1);
¦ ····}
¦ }
¦
¦ fn·cmd_resumir(entrada:·&str)·->·Result<(),·String>·{
¦ ····let·texto·=·std::fs::read_to_string(entrada).map_err(|_|·format!("não·li·o·arquivo·{entrada}"))?;
¦ ····let·medidas·=·ler_medidas(&texto)?;
¦ ····println!("{}",·zylos_bancada::relatorio::resumir(&medidas).em_markdown());
¦ ····Ok(())
¦ }
¦
¦ fn·cmd_comparar(entrada_a:·&str,·entrada_b:·&str)·->·Result<(),·String>·{
¦ ····let·a·=·ler_medidas(&std::fs::read_to_string(entrada_a).map_err(|_|·format!("não·li·o·arquivo·{entrada_a}"))?)?;
¦ ····let·b·=·ler_medidas(&std::fs::read_to_string(entrada_b).map_err(|_|·format!("não·li·o·arquivo·{entrada_b}"))?)?;
¦ ····println!("{}",·zylos_bancada::relatorio::comparar(&a,·&b).em_markdown());
¦ ····Ok(())
¦ }
¦
¦ fn·cmd_planejar(modelo_json:·&str,·maquina_json:·&str,·contexto:·usize,·bits_kv:·u32)·->·Result<(),·String>·{
¦ ····let·ler·=·|c:·&str|·std::fs::read_to_string(c).map_err(|_|·format!("não·li·o·arquivo·{c}"));
¦ ····let·modelo:·zylos_bancada::planejador::Modelo·=·serde_json::from_str(&ler(modelo_json)?)¦ ········.map_err(|e|·format!("modelo-json·inválido:·{e}"))?;
¦ ····let·maquina:·zylos_bancada::planejador::Maquina·=·serde_json::from_str(&ler(maquina_json)?)
¦ ········.map_err(|e|·format!("maquina-json·inválido:·{e}"))?;
¦ ····let·pedido·=·zylos_bancada::planejador::Pedido·{·contexto_tokens:·contexto,·bits_kv·};
¦ ····let·plano·=·zylos_bancada::planejador::planejar(&modelo,·&maquina,·&pedido);
¦ ····println!("{}",·serde_json::to_string_pretty(&plano).map_err(|e|·e.to_string())?);
¦ ····Ok(())
¦ }
¦
¦ /// Lê medidas em JSONL (uma por linha), ignorando linhas vazias.
¦ fn·ler_medidas(texto:·&str)·->·Result<Vec<zylos_bancada::medicao::Medida>,·String>·{
¦ ····let·mut·medidas·=·Vec::new();
¦ ····for·(i,·linha)·in·texto.lines().enumerate()·{
¦ ········let·linha·=·linha.trim();
¦ ········if·linha.is_empty()·{·continue;·}
¦ ········medidas.push(serde_json::from_str(linha).map_err(|e|·format!("linha·{}·inválida:·{e}",·i·+·1))?);
¦ ····}¦ ····Ok(medidas)
¦ }
¦
¦ /// Converte·"0,2000,8000"·em·lista·de·números,·sem·aceitar·sobras.¦ fn·lista_usize(texto:·&str)·->·Result<Vec<usize>,·String>·{
¦ ····let·mut·lista·=·Vec::new();
¦ ····for·parte·in·texto.split(',')·{
¦ ········let·parte·=·parte.trim();
¦ ········match·parte.parse::<usize>()·{
¦ ············Ok(valor)·=>·lista.push(valor),
¦ ············Err(_)·=>·return·Err(format!("não·é·número:·{parte:?}")),¦ ········}
¦ ····}
¦ ····if·lista.is_empty()·{·return·Err("lista·vazia".to_string());·}¦ ····Ok(lista)
¦ }
¦
¦ #[cfg(test)]
¦ mod·testes·{¦ ····use·super::*;
¦
¦ ····#[test]
¦ ····fn·lista_de_usize_ok()·{
¦ ········assert_eq!(lista_usize("0,·2000,8000").unwrap(),·vec![0,·2000,·8000]);
¦ ····}
¦¦ ····#[test]¦ ····fn·lista_de_usize_ruim()·{¦ ········assert!(lista_usize("").is_err());¦ ········assert!(lista_usize("12,x").is_err());
¦ ····}
¦
¦ ····#[test]
¦ ····fn·ler_medidas_vazio_e_ruim()·{
¦ ········assert_eq!(ler_medidas("\n·\n").unwrap(),·Vec::new());
¦ ········assert!(ler_medidas("{·}\nlixo").is_err());
¦ ····}
¦ }

— claude-sonnet-5-5 via GhostCLI · entrada 1029 / saída 6979 tokens
