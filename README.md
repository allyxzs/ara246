# ARA 246 — Newsletters Pessoais

![Demonstração do ARA 246](assets/demo.gif)

<img src="assets/logo.svg" width="96" alt="Logo: envelope âmbar com selo de carta">

> **Cartas regulares para uma audiência fiel — cadência, abertura e as
> seções que sustentam a edição.**

O ARA 246 lê o histórico da sua newsletter (edições, assinantes, aberturas,
cliques e seções) e devolve o retrato editorial: a **edição herói**, a
**cadência** real contra a meta, o **atraso** da próxima carta, o
**crescimento da lista** e o **sumário fixo** que virou assinatura. Tudo na
sua máquina: nenhum e-mail é enviado, nenhuma lista sai daqui.

![Página editorial preto âmbar do ARA 246](assets/print.png)

## O que ele faz

- **Edição herói** — a carta com maior taxa de abertura, em destaque
  serifado, com tempo de leitura estimado (200 palavras/min).
- **Cadência sob controle** — intervalo médio, desvio máximo da meta,
  próxima edição prevista e dias de atraso.
- **Audiência** — assinantes atuais, crescimento total e por edição,
  cancelamentos, abertura e clique médios.
- **Sumário fixo** — quais seções aparecem em quantas edições e com quantas
  palavras em média: a assinatura da carta, para proteger.
- **Notas do editor** — recomendações concretas: atraso, cadência
  irregular, edição que abriu mal, seção-assinatura.
- **Privacidade** — segredos (`token=...`) e e-mails no texto são
  mascarados na saída.

## Demo conferida (offline, dados fictícios)

```console
$ ./bin/ara246 demo
{"agente":"ara246","nome":"Carta da Varanda","referencia":"2026-12-16",
 "cadencia_dias":7,"total_edicoes":5,"assinantes_atuais":924,
 "crescimento_total_pct":14,"abertura_media":53,"clique_medio":26,
 "intervalo_medio":8,"desvio_cadencia":4,"proxima_prevista":"2026-12-13",
 "dias_atraso":3,"edicao_heroi":"#45 Dezembro sem pressa","saude":52, ...}
```

A “Carta da Varanda” cresce (+14%) e abre bem (53%), mas a edição #43
atrasou 4 dias, abriu só 42% — e a próxima já está 3 dias atrasada. É
exatamente o tipo de coisa que a audiência fiel nota em silêncio.

![Abertura por edição](assets/grafico.svg)

## Como rodar

Requer Rust (cargo) — zero crates externas, só a biblioteca padrão.

```bash
./bin/ara246 demo                               # demonstração
./bin/ara246 analisar exemplo/carta-exemplo.json
./bin/ara246 grafico assets/grafico.svg
./bin/ara246 serve                              # http://127.0.0.1:2460
make check                                      # testes + diff do gráfico
```

## Formato de entrada

```json
{
  "nome": "Carta da Varanda", "referencia": "2026-12-16",
  "cadencia_dias": 7,
  "edicoes": [{
    "numero": 45, "titulo": "Dezembro sem pressa", "data": "2026-12-06",
    "assinantes": 924, "aberturas": 545, "cliques": 163,
    "cancelamentos": 1,
    "secoes": [{"nome": "Carta", "palavras": 430},
               {"nome": "Achados", "palavras": 205}]
  }]
}
```

## API local

| Rota | O que devolve |
|---|---|
| `GET /api/health` | `{"ok":true,"agente":"ara246","porta":2460}` |
| `GET /api/demo` | análise da demonstração |
| `POST /api/analisar` | análise do JSON enviado no corpo |

O servidor escuta só em `127.0.0.1:2460`.

## Testes

```bash
cargo test   # 10 testes
```

Cobrem núcleo (cadência, atraso, taxas, seções, datas, mascaramento),
parser JSON recursivo, gráfico determinístico e página.

## Privacidade

Local e privado por desenho: sem rede externa, sem CDN, sem telemetria.
O agente **não envia** e-mail para ninguém — analisa os números que você
colar ou o arquivo que indicar, mascarando segredos na saída.

## Licença

MIT © 2026 allyxzs
