# ARA 995 · Simulação de Universos

![demo](assets/demo.gif)

<p align="center"><img src="assets/logo.svg" width="140" alt="Esfera armilar de latão do ARA 995"></p>

**Mundos inteiros simulados em detalhe crescente — gire a manivela e veja o custo.**

> **Simulação de brinquedo, rotulada como tal.** Partículas/galáxias
> simplificadas em 2D, unidades arbitrárias, gravidade suavizada e expansão
> por passo. Não é cosmologia, não é previsão física e não substitui nenhum
> modelo científico: é um instrumento didático para sentir, com números,
> como cada nível de detalhe multiplica o custo de simular um mundo.

## O que faz

- **Universo de brinquedo determinístico**: corpos nascem num disco a partir
  de uma semente (xorshift64*, sem crates), orbitam sob gravidade mútua
  par a par com suavização (*softening*) e expansão fracionária por passo.
  Mesma semente, mesmo universo — byte a byte.
- **Níveis de detalhe crescentes**: 0 partícula → 1 galáxia → 2 sistema
  estelar → 3 planeta. O detalhe **não** simula cada subentidade: ele
  declara quantas entidades cada corpo representa e quanto custaria
  detalhá-lo. A conta é o recado.
- **Custo computacional estimado**: entidades representadas, operações
  (N×(N−1)×passos×fator do nível), memória de metadados e tempo estimado
  de ordem de grandeza (~80 milhões de interações simples/s), sempre
  rotulado como estimativa.
- **Métricas do estado final**: energia inicial → final (com a deriva,
  sem esconder), momento angular, raio médio/máximo e aglomerados por
  ligação simples (distância < 1,5).
- **Esfera armilar antiga interativa**: anéis de latão inclinados girando
  em ritmos diferentes sobre pedestal de madeira, estrelas dentro são os
  corpos simulados, manivelas na base ajustam semente, corpos, passos e
  nível de detalhe. 100% local, sem CDN nem fontes externas.

## Demonstração (saída real, conferida)

```console
$ ./bin/ara995 demo
ARA 995 · Simulação de Universos — esfera armilar de brinquedo
SIMULAÇÃO DE BRINQUEDO (didática, rotulada): partículas/galáxias simplificadas
em 2D, unidades arbitrárias. Não é cosmologia nem previsão física.

semente 995 · 48 corpos · 120 passos · detalhe 1 (galáxia) · expansão 0,0020 /passo · gravidade 1,00
entidades representadas neste nível: 5.760 (subentidades resumidas, não simuladas uma a uma)

energia inicial -165,3939 → final -127,1097 (deriva 23,15%)
momento angular total 83,9918
raio médio 8,066 · raio máximo 11,204
aglomerados (ligação < 1,5): 20 · maior aglomerado: 6 corpos

custo estimado deste nível: 2.165.760 operações · 4.608 bytes de metadados · ~0,027 s
(estimativa de ordem de grandeza: ~80 milhões de interações simples/s)

Custo do detalhe — 48 corpos × 120 passos (estimativa de ordem de grandeza,
~80 milhões de interações simples/s; detalhe não simula cada subentidade):
  nível 0 partícula        representa         48 entidades ·        270.720 operações · memória 1.536 bytes · ~0,003 s estimados
      um ponto com massa, posição e velocidade
  nível 1 galáxia          representa      5.760 entidades ·      2.165.760 operações · memória 4.608 bytes · ~0,027 s estimados
      cada corpo vira uma galáxia agregada (disco + halo resumidos)
  nível 2 sistema estelar  representa     40.800 entidades ·     17.326.080 operações · memória 12.288 bytes · ~0,217 s estimados
      estrelas e planetas resumidos dentro de cada galáxia
  nível 3 planeta          representa    249.600 entidades ·    138.608.640 operações · memória 49.152 bytes · ~1,733 s estimados
      superfície, clima e relevo resumidos por planeta

Data de referência fixa da demo: 2026-12-16 · dados fictícios, offline.
```

A deriva de energia aparece de propósito: expansão injeta escala a cada
passo e o integrador é simples — brinquedo honesto mostra as próprias
costuras em vez de fingir precisão.

![print da esfera armilar](assets/print.png)

![carta da esfera com o custo por nível](assets/grafico.svg)

## Como rodar

Requer Rust (cargo) — nenhuma crate externa é baixada.

```console
./bin/ara995 demo                          # demonstração fixa
./bin/ara995 simular exemplo/universo.json # simula com os seus parâmetros
./bin/ara995 niveis exemplo/universo.json  # tabela de custo dos 4 níveis
./bin/ara995 grafico assets/grafico.svg    # esfera em SVG (determinística)
./bin/ara995 serve                         # http://127.0.0.1:9950/
./bin/ara995 --version
make check                                 # testes + grafico byte a byte
```

### Parâmetros (JSON)

```json
{"semente": 995, "particulas": 48, "passos": 120, "detalhe": 1, "expansao": 0.002, "gravidade": 1.0}
```

Campos ausentes usam os valores da demo. Intervalos: `particulas` 2–400,
`passos` 0–5000, `detalhe` 0–3, `expansao` 0–0,1 por passo,
`gravidade` 0–10 (unidades do brinquedo). Fora do intervalo, erro nomeado.

## API local

Servidor apenas em `127.0.0.1:9950`:

| Rota | O que devolve |
|---|---|
| `GET /` | a esfera armilar interativa |
| `GET /api/health` | `{"ok":true,"agente":"ara995","nome":"Simulação de Universos","porta":9950}` |
| `GET /api/demo` | resultado completo da demo em JSON (corpos, métricas, custo dos 4 níveis) |
| `POST /api/simular` | corpo JSON de parâmetros → resultado da simulação |

Todo resultado JSON carrega `"brinquedo":true` e o rótulo
`"simulação de brinquedo didática, não é cosmologia"`.

## Testes

13 testes de integração em `tests/integracao.rs`: âncoras da demo,
determinismo na semente, zero passos, voo reto sem gravidade, expansão
afastando corpos, validação de parâmetros, custo crescente por nível
(nível 3 = 512× o nível 0), JSON do exemplo e erros nomeados, rótulo de
brinquedo nos relatórios, gráfico determinístico, API
(health/demo/POST/erros) e página-objeto sem rede externa.

```console
cargo test
make check   # testes + grafico regenerado e conferido com diff
```

## Privacidade

Local e privado por construção: servidor só em `127.0.0.1`, sem rede
externa, sem CDN, sem telemetria, sem contas. Só a biblioteca padrão do
Rust — zero dependências. Os seus parâmetros nunca saem da máquina.

## Licença

MIT © 2026 allyxzs — veja [LICENSE](LICENSE).
