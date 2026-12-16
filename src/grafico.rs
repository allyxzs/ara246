//! Gráfico SVG determinístico: taxa de abertura por edição.

use crate::nucleo::{demo, Resultado};

pub fn grafico_svg(resultado: Option<&Resultado>) -> String {
    let padrao;
    let r = match resultado {
        Some(r) => r,
        None => {
            padrao = demo();
            &padrao
        }
    };
    let mut barras = String::new();
    let mut x = 56;
    for e in &r.edicoes {
        let altura = (e.taxa_abertura * 3).max(4);
        let y = 300 - altura;
        barras.push_str(&format!(
            "<rect x=\"{x}\" y=\"{y}\" width=\"64\" height=\"{altura}\" rx=\"10\" fill=\"#f59e0b\"/>\
             <text x=\"{}\" y=\"{}\" class=\"num\">{}</text>\
             <text x=\"{}\" y=\"326\" class=\"rot\">#{}</text>",
            x + 14,
            y - 10,
            e.taxa_abertura,
            x + 16,
            e.numero
        ));
        x += 104;
    }
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"640\" height=\"360\" viewBox=\"0 0 640 360\">\
         <style>.tit{{font:700 24px Georgia,serif;fill:#fef3c7}}\
         .sub{{font:14px sans-serif;fill:#fbbf24}}\
         .rot{{font:600 15px sans-serif;fill:#fde68a}}\
         .num{{font:700 18px sans-serif;fill:#f59e0b}}</style>\
         <rect width=\"640\" height=\"360\" rx=\"24\" fill=\"#0c0a09\"/>\
         <text x=\"36\" y=\"46\" class=\"tit\">ARA 246 · Newsletters Pessoais</text>\
         <text x=\"36\" y=\"72\" class=\"sub\">Taxa de abertura (%) por edição — {}</text>\
         <line x1=\"40\" y1=\"300\" x2=\"600\" y2=\"300\" stroke=\"#78350f\" stroke-width=\"2\"/>\
         {barras}</svg>\n",
        crate::json::escapar(&r.nome)
    )
}
