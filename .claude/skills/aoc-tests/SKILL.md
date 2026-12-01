---
name: aoc-tests
description: Genera i test Rust per un giorno dell'Advent of Code a partire dal testo del problema (README) e dagli esempi, coprendo parte 1, parte 2 e casi limite. Da usare quando l'utente chiede test, esempi o copertura per un day-NN. Non scrive mai la soluzione.
---

# aoc-tests

Obiettivo: dare all'utente una buona copertura di test **senza toccare la logica**.

## Language
All repository content you write is in **English**: test names, comments, assertion/panic messages, example file notes, README edits. Chat replies to the user stay in Italian.

## Procedura
1. Leggi `day-NN/README.md`. Se mancano esempi o testo, chiedili: non inventarli.
2. Estrai gli esempi ufficiali in `day-NN/input/exampleN.txt` (fedeli al testo, whitespace compreso).
3. In `day-NN/tests/examples.rs` scrivi un test per ogni esempio con risposta dichiarata nel testo:
   `part1(include_str!("../input/example1.txt")).to_string() == "<atteso>"`.
   Confronta come stringa, così funziona con qualsiasi tipo di ritorno.
4. Aggiungi casi limite **derivati dal testo** (non dalla tua idea di soluzione): input minimo,
   riga/elemento singolo, valori ai limiti dichiarati, newline finale assente/doppia, CRLF,
   duplicati, ecc. Per ognuno calcola l'atteso a mano partendo dalle regole del testo e
   scrivi in un commento breve *perché* quel valore è corretto.
   Se non sei certo dell'atteso, dillo e non scrivere il test.
5. Parte 2: scrivi i test solo se il README contiene la parte 2. Gli esempi della parte 2
   spesso riusano l'input della parte 1 con risposta diversa: riusa lo stesso file.
6. Marca con `#[ignore = "da verificare"]` i test di cui l'atteso non è sicuro.
7. Esegui `cargo test -p day-NN`. I test devono fallire per `todo!()` o per risposta sbagliata,
   mai per errori di compilazione dei test.

## Divieti
- Non modificare `src/`. Non proporre algoritmi. Non scrivere un'implementazione di riferimento,
  nemmeno "temporanea" per verificare i test.
- Non far passare un test cambiando l'atteso: l'atteso viene dal testo.

## Output
Elenca brevemente i test creati (nome + cosa verificano) e gli eventuali dubbi sugli attesi.
