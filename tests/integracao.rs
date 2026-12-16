use ara246::{grafico, json, nucleo};

#[test]
fn demo_deterministica_e_coerente() {
    let a = nucleo::demo();
    let b = nucleo::demo();
    assert_eq!(a.para_json(), b.para_json());
    assert_eq!(a.edicoes.len(), 5);
    assert_eq!(a.assinantes_atuais, 924);
    assert_eq!(a.nome, "Carta da Varanda");
}

#[test]
fn cadencia_e_atraso() {
    let d = nucleo::demo();
    // Última edição 2026-12-06 + 7 dias = 2026-12-13; referência 12-16.
    assert_eq!(d.proxima_prevista, "2026-12-13");
    assert_eq!(d.dias_atraso, 3);
    assert_eq!(d.desvio_cadencia, 4); // 11-11 -> 11-22 = 11 dias
}

#[test]
fn taxas_e_heroi() {
    let d = nucleo::demo();
    let ultima = d.edicoes.last().unwrap();
    assert_eq!(ultima.taxa_abertura, 59); // 545/924
    assert!(d.heroi.starts_with("#44") || d.heroi.starts_with("#45"));
    assert!(d.abertura_media >= 50 && d.abertura_media <= 60);
}

#[test]
fn secoes_assinatura() {
    let d = nucleo::demo();
    let carta = d.secoes.iter().find(|s| s.0 == "Carta").unwrap();
    assert_eq!(carta.1, 5);
    assert!(d.recomendacoes.iter().any(|r| r.contains("Carta")));
}

#[test]
fn datas_ida_e_volta() {
    for data in ["2026-12-16", "2024-02-29", "2027-01-01", "2026-11-04"] {
        assert_eq!(nucleo::data_de_dias(nucleo::dias(data)), data);
    }
    assert_eq!(nucleo::dias("2026-12-13") - nucleo::dias("2026-12-06"), 7);
}

#[test]
fn mascaramento() {
    let entrada = r#"{"nome":"Carta token=segredo123","edicoes":[
      {"numero":1,"titulo":"Oi ana@exemplo.com","data":"2026-12-01",
       "assinantes":10,"aberturas":5,"cliques":1,"cancelamentos":0,
       "secoes":[{"nome":"Carta","palavras":200}]}]}"#;
    let r = nucleo::analisar(&json::parse(entrada).unwrap()).unwrap();
    let texto = r.para_json();
    assert!(!texto.contains("segredo123"));
    assert!(!texto.contains("ana@exemplo"));
    assert!(texto.contains("•••"));
}

#[test]
fn json_recursivo_e_erro() {
    let v = json::parse(r#"{"a":[1,{"b":"ç"}],"c":true}"#).unwrap();
    assert_eq!(v.get("a").unwrap().lista().len(), 2);
    assert!(json::parse("{quebrado").is_err());
    assert!(nucleo::analisar(&json::parse("[1]").unwrap()).is_err());
}

#[test]
fn grafico_deterministico() {
    assert_eq!(grafico::grafico_svg(None), grafico::grafico_svg(None));
    assert!(grafico::grafico_svg(None).contains("Carta da Varanda"));
}
