---
name: aoc-review
description: Review di una soluzione AoC già funzionante (risposte accettate) su idiomi Rust, leggibilità e performance. Da usare solo quando l'utente dice di aver finito il giorno e chiede un parere.
---

# aoc-review

Da usare **solo a soluzione conclusa** (l'utente conferma di aver ottenuto le stelle).

## Language
Any code or comment you propose or write in the repo is in **English**. Chat feedback to the user stays in Italian.

## Procedura
1. Leggi `src/lib.rs` e lancia i test; misura il tempo con `cargo run -p day-NN --release` se utile.
2. Commenta: idiomi Rust (iteratori, ownership, errori), leggibilità, allocazioni inutili,
   complessità se rilevante, gestione dell'input.
3. Proponi miglioramenti come osservazioni; non riscrivere il file. Mostra al massimo piccoli
   frammenti illustrativi su idiomi del linguaggio, non sulla logica.
4. Segnala test mancanti e suggerisci di rilanciare `aoc-tests` se serve.
