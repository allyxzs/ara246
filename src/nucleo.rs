//! Núcleo do ARA 246 — Newsletters Pessoais.
//!
//! Cartas regulares para uma audiência fiel, 100% local: cadência,
//! abertura, cliques, crescimento da lista e as seções que sustentam a
//! edição. Nenhum e-mail é enviado — o agente só analisa os números que
//! você colar ou o arquivo JSON que indicar. Segredos são mascarados.

use crate::json::{self, Valor};
use std::collections::BTreeMap;

pub const VERSAO: &str = "1.0.0";
pub const PORTA: u16 = 2460;
pub const REFERENCIA: &str = "2026-12-16";

/// Mascara `token=...`, `senha: ...` e e-mails: nunca ecoa o valor inteiro.
pub fn mascarar(texto: &str) -> String {
    let mut saida = String::new();
    for palavra in texto.split_whitespace() {
        let minuscula = palavra.to_lowercase();
        let segredo = ["senha", "token", "chave", "api_key", "api-key",
                       "segredo", "password"]
            .iter()
            .any(|k| minuscula.starts_with(&format!("{k}="))
                || minuscula.starts_with(&format!("{k}:")));
        if segredo {
            let corte = palavra.find(['=', ':']).unwrap_or(0);
            saida.push_str(&palavra[..=corte]);
            saida.push_str("••• ");
        } else if palavra.contains('@') && palavra.contains('.') {
            let (antes, depois) = palavra.split_once('@').unwrap();
            saida.push_str(&format!(
                "{}•••@{} ",
                antes.chars().next().unwrap_or('•'),
                depois
            ));
        } else {
            saida.push_str(palavra);
            saida.push(' ');
        }
    }
    saida.trim().to_string()
}

/// Dias desde a época civil (algoritmo de Howard Hinnant).
pub fn dias(data: &str) -> i64 {
    let p: Vec<i64> = data
        .split('-')
        .map(|x| x.trim().parse().unwrap_or(0))
        .collect();
    if p.len() != 3 {
        return 0;
    }
    let (mut ano, mes, dia) = (p[0], p[1], p[2]);
    if mes <= 2 {
        ano -= 1;
    }
    let era = if ano >= 0 { ano } else { ano - 399 } / 400;
    let yoe = ano - era * 400;
    let mp = (mes + 9) % 12;
    let doy = (153 * mp + 2) / 5 + dia - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + doe - 719468
}

pub fn data_de_dias(z: i64) -> String {
    let z = z + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let ano = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let dia = doy - (153 * mp + 2) / 5 + 1;
    let mes = if mp < 10 { mp + 3 } else { mp - 9 };
    let ano = if mes <= 2 { ano + 1 } else { ano };
    format!("{ano:04}-{mes:02}-{dia:02}")
}

#[derive(Debug, Clone)]
pub struct Edicao {
    pub numero: i64,
    pub titulo: String,
    pub data: String,
    pub assinantes: i64,
    pub aberturas: i64,
    pub cliques: i64,
    pub cancelamentos: i64,
    pub palavras: i64,
    pub minutos_leitura: i64,
    pub taxa_abertura: i64,
    pub taxa_clique: i64,
    pub crescimento: i64,
    pub secoes: Vec<(String, i64)>,
}

#[derive(Debug, Clone)]
pub struct Resultado {
    pub nome: String,
    pub referencia: String,
    pub cadencia_dias: i64,
    pub edicoes: Vec<Edicao>,
    pub assinantes_atuais: i64,
    pub crescimento_total_pct: i64,
    pub abertura_media: i64,
    pub clique_medio: i64,
    pub cancelamentos_total: i64,
    pub intervalo_medio: i64,
    pub desvio_cadencia: i64,
    pub proxima_prevista: String,
    pub dias_atraso: i64,
    pub heroi: String,
    pub secoes: Vec<(String, i64, i64)>, // nome, edições, palavras médias
    pub saude: i64,
    pub recomendacoes: Vec<String>,
}

fn pct(parte: i64, todo: i64) -> i64 {
    if todo <= 0 {
        0
    } else {
        (100.0 * parte as f64 / todo as f64).round() as i64
    }
}

pub fn analisar(dados: &Valor) -> Result<Resultado, String> {
    if !matches!(dados, Valor::Objeto(_)) {
        return Err("entrada deve ser um objeto JSON".to_string());
    }
    let nome = mascarar(dados.get("nome").map(|v| v.texto()).unwrap_or("Minha carta"));
    let referencia = dados
        .get("referencia")
        .map(|v| v.texto().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| REFERENCIA.to_string());
    let cadencia = dados
        .get("cadencia_dias")
        .map(|v| v.numero() as i64)
        .filter(|n| *n > 0)
        .unwrap_or(7);

    let mut edicoes: Vec<Edicao> = Vec::new();
    for bruto in dados.get("edicoes").map(|v| v.lista()).unwrap_or(&[]) {
        let secoes: Vec<(String, i64)> = bruto
            .get("secoes")
            .map(|v| v.lista())
            .unwrap_or(&[])
            .iter()
            .map(|s| {
                (
                    mascarar(s.get("nome").map(|v| v.texto()).unwrap_or("Seção")),
                    s.get("palavras").map(|v| v.numero() as i64).unwrap_or(0),
                )
            })
            .collect();
        let palavras: i64 = secoes.iter().map(|(_, p)| p).sum();
        let assinantes = bruto.get("assinantes").map(|v| v.numero() as i64).unwrap_or(0);
        let aberturas = bruto.get("aberturas").map(|v| v.numero() as i64).unwrap_or(0);
        let cliques = bruto.get("cliques").map(|v| v.numero() as i64).unwrap_or(0);
        edicoes.push(Edicao {
            numero: bruto.get("numero").map(|v| v.numero() as i64).unwrap_or(0),
            titulo: mascarar(bruto.get("titulo").map(|v| v.texto()).unwrap_or("Sem título")),
            data: bruto.get("data").map(|v| v.texto().to_string()).unwrap_or_default(),
            assinantes,
            aberturas,
            cliques,
            cancelamentos: bruto
                .get("cancelamentos")
                .map(|v| v.numero() as i64)
                .unwrap_or(0),
            palavras,
            minutos_leitura: ((palavras as f64 / 200.0).ceil() as i64).max(1),
            taxa_abertura: pct(aberturas, assinantes),
            taxa_clique: pct(cliques, aberturas),
            crescimento: 0,
            secoes,
        });
    }
    edicoes.sort_by_key(|e| dias(&e.data));
    for i in 1..edicoes.len() {
        edicoes[i].crescimento = edicoes[i].assinantes - edicoes[i - 1].assinantes;
    }

    let n = edicoes.len() as i64;
    let media = |f: &dyn Fn(&Edicao) -> i64| -> i64 {
        if n == 0 { 0 } else { (edicoes.iter().map(f).sum::<i64>() as f64 / n as f64).round() as i64 }
    };
    let abertura_media = media(&|e| e.taxa_abertura);
    let clique_medio = media(&|e| e.taxa_clique);
    let assinantes_atuais = edicoes.last().map(|e| e.assinantes).unwrap_or(0);
    let primeiro = edicoes.first().map(|e| e.assinantes).unwrap_or(0);
    let crescimento_total_pct = if primeiro > 0 {
        ((assinantes_atuais - primeiro) as f64 * 100.0 / primeiro as f64).round() as i64
    } else {
        0
    };
    let intervalos: Vec<i64> = edicoes
        .windows(2)
        .map(|j| dias(&j[1].data) - dias(&j[0].data))
        .collect();
    let intervalo_medio = if intervalos.is_empty() {
        cadencia
    } else {
        (intervalos.iter().sum::<i64>() as f64 / intervalos.len() as f64).round() as i64
    };
    let desvio_cadencia = intervalos
        .iter()
        .map(|i| (i - cadencia).abs())
        .max()
        .unwrap_or(0);
    let ultima = edicoes.last().map(|e| dias(&e.data)).unwrap_or(dias(&referencia));
    let proxima = ultima + cadencia;
    let dias_atraso = (dias(&referencia) - proxima).max(0);
    let heroi = edicoes
        .iter()
        .max_by_key(|e| e.taxa_abertura)
        .map(|e| format!("#{} {}", e.numero, e.titulo))
        .unwrap_or_default();

    let mut mapa_secoes: BTreeMap<String, (i64, i64)> = BTreeMap::new();
    for e in &edicoes {
        for (nome_s, palavras) in &e.secoes {
            let entrada = mapa_secoes.entry(nome_s.clone()).or_default();
            entrada.0 += 1;
            entrada.1 += palavras;
        }
    }
    let mut secoes: Vec<(String, i64, i64)> = mapa_secoes
        .into_iter()
        .map(|(nome_s, (vezes, total))| (nome_s, vezes, total / vezes.max(1)))
        .collect();
    secoes.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));

    let regularidade = (100 - desvio_cadencia * 8).clamp(0, 100);
    // Clique de 40% sobre aberturas já é excelente: normaliza p/ 0–100.
    let clique_norm = (clique_medio as f64 * 2.5).min(100.0);
    let saude = ((abertura_media as f64 * 0.40)
        + (clique_norm * 0.25)
        + (regularidade as f64 * 0.35)
        - dias_atraso as f64 * 3.0)
        .round()
        .clamp(0.0, 100.0) as i64;

    let mut recomendacoes = Vec::new();
    if dias_atraso > 0 {
        recomendacoes.push(format!(
            "A próxima edição estava prevista para {} e está {dias_atraso} dia(s) atrasada — audiência fiel perdoa, mas nota.",
            data_de_dias(proxima)
        ));
    }
    if desvio_cadencia >= 3 {
        recomendacoes.push(format!(
            "Cadência irregular: desvio de até {desvio_cadencia} dias da meta de {cadencia}. Trave um dia fixo da semana."
        ));
    }
    if let Some(pior) = edicoes.iter().min_by_key(|e| e.taxa_abertura) {
        if pior.taxa_abertura + 10 < abertura_media {
            recomendacoes.push(format!(
                "A edição #{} (“{}”) abriu {}%, bem abaixo da média de {abertura_media}% — revise o assunto dela.",
                pior.numero, pior.titulo, pior.taxa_abertura
            ));
        }
    }
    if let Some((nome_s, vezes, _)) = secoes.first() {
        if n > 0 && *vezes == n {
            recomendacoes.push(format!(
                "“{nome_s}” aparece em todas as {n} edições: é a assinatura da carta, proteja-a."
            ));
        }
    }

    Ok(Resultado {
        nome,
        referencia,
        cadencia_dias: cadencia,
        cancelamentos_total: edicoes.iter().map(|e| e.cancelamentos).sum(),
        edicoes,
        assinantes_atuais,
        crescimento_total_pct,
        abertura_media,
        clique_medio,
        intervalo_medio,
        desvio_cadencia,
        proxima_prevista: data_de_dias(proxima),
        dias_atraso,
        heroi,
        secoes,
        saude,
        recomendacoes,
    })
}

pub const DEMO_JSON: &str = r#"{
  "nome": "Carta da Varanda",
  "referencia": "2026-12-16",
  "cadencia_dias": 7,
  "edicoes": [
    {"numero": 41, "titulo": "O quintal em novembro", "data": "2026-11-04",
     "assinantes": 812, "aberturas": 421, "cliques": 96, "cancelamentos": 3,
     "secoes": [{"nome": "Carta", "palavras": 420}, {"nome": "Achados", "palavras": 180},
                {"nome": "Uma pergunta", "palavras": 60}]},
    {"numero": 42, "titulo": "Receitas de chuva", "data": "2026-11-11",
     "assinantes": 845, "aberturas": 463, "cliques": 121, "cancelamentos": 2,
     "secoes": [{"nome": "Carta", "palavras": 390}, {"nome": "Achados", "palavras": 210},
                {"nome": "Uma pergunta", "palavras": 55}]},
    {"numero": 43, "titulo": "Carta atrasada, café forte", "data": "2026-11-22",
     "assinantes": 851, "aberturas": 357, "cliques": 71, "cancelamentos": 6,
     "secoes": [{"nome": "Carta", "palavras": 510}, {"nome": "Achados", "palavras": 140}]},
    {"numero": 44, "titulo": "O que aprendi com as plantas", "data": "2026-11-29",
     "assinantes": 889, "aberturas": 516, "cliques": 148, "cancelamentos": 2,
     "secoes": [{"nome": "Carta", "palavras": 405}, {"nome": "Achados", "palavras": 195},
                {"nome": "Uma pergunta", "palavras": 70}]},
    {"numero": 45, "titulo": "Dezembro sem pressa", "data": "2026-12-06",
     "assinantes": 924, "aberturas": 545, "cliques": 163, "cancelamentos": 1,
     "secoes": [{"nome": "Carta", "palavras": 430}, {"nome": "Achados", "palavras": 205},
                {"nome": "Uma pergunta", "palavras": 65}]}
  ]
}"#;

pub fn demo() -> Resultado {
    analisar(&json::parse(DEMO_JSON).expect("demo válida")).expect("demo analisável")
}

impl Resultado {
    pub fn para_json(&self) -> String {
        let edicoes: Vec<String> = self
            .edicoes
            .iter()
            .map(|e| {
                let secoes: Vec<String> = e
                    .secoes
                    .iter()
                    .map(|(nome_s, p)| {
                        format!("{{\"nome\":{},\"palavras\":{p}}}", json::texto(nome_s))
                    })
                    .collect();
                format!(
                    "{{\"numero\":{},\"titulo\":{},\"data\":{},\"assinantes\":{},\"aberturas\":{},\"cliques\":{},\"cancelamentos\":{},\"palavras\":{},\"minutos_leitura\":{},\"taxa_abertura\":{},\"taxa_clique\":{},\"crescimento\":{},\"secoes\":[{}]}}",
                    e.numero, json::texto(&e.titulo), json::texto(&e.data),
                    e.assinantes, e.aberturas, e.cliques, e.cancelamentos,
                    e.palavras, e.minutos_leitura, e.taxa_abertura,
                    e.taxa_clique, e.crescimento, secoes.join(",")
                )
            })
            .collect();
        let secoes: Vec<String> = self
            .secoes
            .iter()
            .map(|(nome_s, vezes, media)| {
                format!(
                    "{{\"nome\":{},\"edicoes\":{vezes},\"palavras_medias\":{media}}}",
                    json::texto(nome_s)
                )
            })
            .collect();
        let recs: Vec<String> = self.recomendacoes.iter().map(|r| json::texto(r)).collect();
        format!(
            "{{\"agente\":\"ara246\",\"nome\":{},\"referencia\":{},\"cadencia_dias\":{},\"total_edicoes\":{},\"assinantes_atuais\":{},\"crescimento_total_pct\":{},\"abertura_media\":{},\"clique_medio\":{},\"cancelamentos_total\":{},\"intervalo_medio\":{},\"desvio_cadencia\":{},\"proxima_prevista\":{},\"dias_atraso\":{},\"edicao_heroi\":{},\"saude\":{},\"secoes\":[{}],\"edicoes\":[{}],\"recomendacoes\":[{}]}}",
            json::texto(&self.nome), json::texto(&self.referencia),
            self.cadencia_dias, self.edicoes.len(), self.assinantes_atuais,
            self.crescimento_total_pct, self.abertura_media, self.clique_medio,
            self.cancelamentos_total, self.intervalo_medio, self.desvio_cadencia,
            json::texto(&self.proxima_prevista), self.dias_atraso,
            json::texto(&self.heroi), self.saude,
            secoes.join(","), edicoes.join(","), recs.join(",")
        )
    }
}
