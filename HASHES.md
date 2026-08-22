# Convenção de hashes do ecossistema Ledvar

- **Status:** CONGELADA (v1). Qualquer mudança nesta receita muda hashes = quebra dedup e
  correntes existentes; só com migração coordenada.
- **Escopo:** esta é uma convenção do **ECOSSISTEMA**, não do protocolo Ledvar. O protocolo
  (repo `ledvar`, SPEC congelada) define apenas os hashes **por nó**; outra implementação do
  protocolo pode não ter nada disto e continua conforme. (Decisão registrada: DUVIDAS #1.)
- **Implementação de referência:** o crate `ledvar-snapshot-hash` deste repositório. Os vetores
  golden estão em `tests/golden.rs` — **qualquer** implementação, em
  qualquer linguagem, deve reproduzi-los byte a byte.

---

## 1. Os dois hashes, as duas perguntas

| Hash | Cobre | Responde | Usado para |
|---|---|---|---|
| `snapshot_hash` | só o `content` de cada nó | "a **máquina** mudou?" | timeline de DRIFT |
| `record_hash` | o fato completo (identidade + content + labels + refs) | "o **registro** mudou?" | chave do DEDUP; o lacre que o collector escreve no `fingerprint` do snapshot |

Metadata do snapshot (`timestamp`, `origin_id`, `provider_name`, `fingerprint`,
`parent_origin_id`, `labels` do snapshot) **NÃO participa de nenhum dos dois** — senão toda
coleta viraria linha nova e o write-on-change morreria.

## 2. Regras de serialização (idênticas à SPEC §6.1 do protocolo)

Toda forma canônica abaixo usa **as mesmas regras** da forma canônica do protocolo:

- bytes **UTF-8**;
- ordenação por **code point** (= ordem de bytes UTF-8; **não** UTF-16);
- escaping **mínimo** RFC 8259: só `"`, `\` e controles U+0000..U+001F; `\uXXXX` com hex
  **minúsculo**; todo o resto (acentos, astrais, PUA) passa **verbatim**;
- **NENHUMA normalização Unicode** (sem NFC/NFD/NFKC/NFKD) — a string entra byte a byte como
  observada;
- sem whitespace.

## 3. Formas canônicas dos campos não-protocolares

**`canonical(labels)`** — objeto JSON, chaves ordenadas por code point:

```
{}                                              (labels vazio)
{"description":"credenciais do backup"}
{"controle":"ab","ﬀ":"latin","😀":"astral"}   (ordem: controle < U+FB00 < U+1F600)
```

**`canonical(refs)`** — array JSON de objetos `{"relation":…,"target":…}` (chaves nessa ordem),
tratado como **CONJUNTO**: ordenado por `(relation, target)` e **dedupado** (declaração de
dependência é conjunto, não sequência):

```
[]                                              (refs vazio)
[{"relation":"depends-on","target":"[\"files\",\"etc\",\"mysql\",\"secrets.cnf\"]"}]
```

(O formato do `target` em si — path do alvo como lista JSON canônica — é a decisão DUVIDAS #7.)

## 4. A linha por nó — largura fixa, 4 × 64 hex

```
linha(nó) = identity_key ‖ content_hash ‖ SHA256(canonical(labels)) ‖ SHA256(canonical(refs))
```

- `identity_key` e `content_hash` vêm **do protocolo** (ledvar-core): SHA-256 hex minúsculo das
  formas canônicas de `path` e `content`.
- Os quatro campos são SHA-256 em hex minúsculo = **exatamente 64 chars cada** → a linha tem
  256 chars e **não existem fronteiras para confundir** (segurança por construção: valor hostil
  em label/ref é digerido ANTES de entrar na concatenação; a camada externa só vê `[0-9a-f]`).
- Diagnóstico de graça: comparando as fatias fixas de duas linhas você sabe QUAL campo mudou
  (path/content/labels/refs) sem parsear nada.

## 5. Os hashes do conjunto

Nós ordenados por `identity_key` **ascendente** (ordem de bytes dos hex, que em hex minúsculo é
a ordem de string). Concatenação dos chars hex como bytes UTF-8, sem separadores. SHA-256, hex
minúsculo.

```
snapshot_hash = SHA256( concat_por_nó( identity_key ‖ content_hash ) )
record_hash   = SHA256( concat_por_nó( linha(nó) ) )
```

**Pré-condição (SPEC §9):** o snapshot deve ser bem-formado — valide com a lib do protocolo
antes; input ill-formed é ERRO, nunca um hash.

## 6. Casos-fronteira (congelados)

| Caso | Valor |
|---|---|
| `tree` vazio (ambos os hashes) | `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` |
| `SHA256("{}")` (labels vazio) | `44136fa355b3678a1146ad16f7e8649e94fb4fc21fe77e8310c060f61caaff8a` |
| `SHA256("[]")` (refs vazio) | `4f53cda18c2baa0c0354bb5f9a3ecbe5ed12ab4d8e11ba873c2f11161202b945` |

## 7. Vetor trabalhado (golden)

Snapshot com 2 nós, `tree` propositalmente fora de ordem:

```json
{ "protocol_version": "0.1.0", "origin_id": "srv-web-01", "provider_name": "files",
  "timestamp": 1783209600,
  "tree": [
    { "path": ["files","opt","backup","backup.sh"],
      "content": { "mode": ["0744"], "owner": ["root"], "type": ["file"] },
      "refs": [ { "relation": "depends-on",
                  "target": "[\"files\",\"etc\",\"mysql\",\"secrets.cnf\"]" } ] },
    { "path": ["files","etc","mysql","secrets.cnf"],
      "content": { "mode": ["0600"], "owner": ["root"], "type": ["file"] },
      "labels": { "description": "credenciais do backup" } }
  ] }
```

Intermediários:

```
backup.sh   : I₁ = 49f3844ff642157f02154bd812f06ae09404b259f0ba4c24d8bc21510360ef90
              C₁ = 25913c0936e870e25ac7a767eb991c58e18aa3a592624f90fe213e7c18bc22c5
              L₁ = 44136fa355b3678a1146ad16f7e8649e94fb4fc21fe77e8310c060f61caaff8a   (labels {})
              R₁ = 61dbaeb188d381ddc0659aeb5fc32f53ef8b816b4a23d8172deb68327a0db88a
secrets.cnf : I₂ = 2a2ed9213d370d36db7daf2bcb57b030132534769da2071d335ee4dfb0e903b9
              C₂ = 9c886631cc1c978cad6b0528c18e63be3298c4188f74afd329568c5c88ee77be
              L₂ = b6f9fe48d3a52b14e95f81dd36bac32ec331f575848454debeb0c31e55eb773a
              R₂ = 4f53cda18c2baa0c0354bb5f9a3ecbe5ed12ab4d8e11ba873c2f11161202b945   (refs [])

ordenação: I₂ < I₁  →  concat(linha₂, linha₁)

snapshot_hash = a522575a22ba6b65c7980d86421eff1993d5b9087c6697abdb7b13bf61cc2592
record_hash   = c5509ddba92101faa17cf603b5df79ed4f26da4bd99d9e31ef7cc47b67c6b2d5
```

Propriedade que o vetor demonstra: editar só o label `description` (ou religar o ref) muda o
`record_hash` (linha nova na história) e **não** muda o `snapshot_hash` (não é drift).

## 8. Conformidade

Uma implementação desta convenção (em qualquer linguagem) DEVE:

1. ser conforme ao **protocolo** primeiro (vetores do repo `ledvar`: hashes golden reproduzidos
   + todos os `reject-*` recusados);
2. reproduzir **todos** os vetores de `tests/golden.rs` deste repo —
   incluindo o vetor trabalhado, o tree vazio, o nó mínimo e a forma canônica astral dos labels;
3. recusar (erro, nunca hash) snapshots ill-formed.

## 9. Longevidade

- SHA-256 em tudo, coerente com o protocolo (que fixa SHA-256 nos hashes por nó — o teto de
  segurança é dele; usar digest maior só aqui não elevaria nada).
- As regras da §2 são independentes de versão do Unicode (code points são congelados por
  garantia formal do consórcio; nenhuma operação sensível a tabela — normalização, collation,
  case folding — participa).
- O protocolo é ESTÁVEL em 0.1.x (DRAFT/beta), NÃO "frozen": um MINOR em 0.x pode mover a forma
  canônica (SPEC §10) — e então os hashes do ecossistema mudam junto. Dentro de um MINOR são fixos.
- Se o protocolo trocar de hash (um MINOR em 0.x, ou um MAJOR depois), esta convenção migra junto — outra
  universo de hashes, timelines recomeçam por baseline, como a SPEC §10 já prevê.
