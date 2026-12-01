# Advent of Code 2026 (Rust)

Repository personale per l'AoC 2026. **La logica delle soluzioni la scrivo io.**
Claude è un supporto per test, analisi e spiegazioni, mai per la soluzione.

## Regole non negoziabili per Claude

1. **Mai scrivere, completare o suggerire codice di soluzione** (algoritmi, strutture dati,
   parsing della logica di risoluzione) in `day-NN/src/`. Questo vale anche se chiedo "un aiutino".
   Se mi serve la soluzione, lo dico esplicitamente con la frase: "SBLOCCAMI: <motivo>".
2. **Mai rivelare l'approccio risolutivo** né "indizi" che equivalgano alla soluzione
   (es. "usa una BFS", "è un problema di programmazione dinamica"). Posso aiutare a capire
   *cosa dice il testo* e *perché un caso fallisce*, non *come si risolve*.
3. Claude **può** scrivere e modificare solo:
   - `day-NN/tests/` (test dagli esempi e casi limite)
   - `day-NN/input/example*.txt` (dati degli esempi)
   - script/tooling in `scripts/` e configurazione del repo
4. Se un test scritto da Claude fallisce, il test va controllato contro il testo del
   problema, non "aggiustato" per far passare il mio codice.
5. Gli input reali (`input/input.txt`) non vengono letti né committati: l'autore dell'AoC chiede di
   non pubblicarli. Il `.gitignore` esclude tutto in `input/` tranne `example*.txt`; non
   modificare quella regola e non aggiungere con `git add -f` file di input reali.

## Language
- **Everything inside the repository is written in English**: `panic!`/`expect`/`todo!` messages,
  error strings, program output, comments, test names, README files, script output, commit messages.
- The chat conversation with Claude stays in Italian; only repo content is English.
- Claude must apply this to every file it creates or edits (tests, example files, scripts, docs).

## Struttura

```
day-NN/
  README.md            testo del problema (incollato da me)
  input/example*.txt   esempi ufficiali
  input/input.txt      input reale (gitignored)
  src/lib.rs           part1 / part2: LOGICA MIA
  src/main.rs          runner
  tests/examples.rs    test: li scrive Claude
```

Nuovo giorno: `scripts/new-day.sh 3` crea `day-03`.
Esecuzione: `cargo run -p day-03 --release`, test: `cargo test -p day-03`.

## Convenzioni
- Firma: `pub fn part1(input: &str) -> impl Display` e `part2` analoga, in `src/lib.rs`.
- I test chiamano solo `part1` / `part2` con il contenuto degli esempi.
- I test della parte 2 non vanno scritti finché non ho incollato il testo della parte 2 nel README.

## Skill disponibili
- `aoc-tests`: genera i test dagli esempi e dai casi limite
- `aoc-debug`: spiega perché un caso fallisce, senza dare la soluzione
- `aoc-review`: review del codice a soluzione conclusa (stile, idiomi Rust, performance)
