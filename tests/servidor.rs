//! Sobe o binário numa porta efêmera? O servidor usa a porta fixa 2460;
//! aqui testamos a página e o contrato via biblioteca, sem rede.
use ara246::{nucleo, web};

#[test]
fn pagina_editorial() {
    assert!(web::PAGINA.contains("Newsletters"));
    assert!(web::PAGINA.contains("EDIÇÃO HERÓI"));
    assert!(web::PAGINA.contains("/api/demo"));
    assert!(web::PAGINA.contains("127.0.0.1:2460"));
}

#[test]
fn health_contrato() {
    assert_eq!(nucleo::PORTA, 2460);
    let json = nucleo::demo().para_json();
    assert!(json.contains("\"agente\":\"ara246\""));
    assert!(json.contains("\"saude\":"));
}
