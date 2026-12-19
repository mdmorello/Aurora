# Avvisi di terze parti

Aurora (© 2026 Tiziano Cassone, IU3WJQ) e' software libero: si puo' ridistribuire e modificare secondo i termini della **GNU General Public License versione 3 o, a scelta, successiva** (vedi `LICENSE`). Usa le componenti qui sotto, che mantengono le loro licenze. L'elenco completo e aggiornato delle dipendenze con la licenza di ciascuna e' in `docs/licenze-terze-parti.md`.

## Componenti principali

| Componente | Licenza | Uso |
|---|---|---|
| [Tauri](https://tauri.app) 2 e i suoi plugin | MIT o Apache-2.0 | il programma Windows (finestra, vassoio, avvio automatico, notifiche) |
| [Tokio](https://tokio.rs), [Axum](https://github.com/tokio-rs/axum), Hyper, Serde e le altre librerie Rust | MIT o Apache-2.0 (alcune BSD, ISC, Zlib, Unicode, MPL-2.0) | il core |
| [secret-service](https://crates.io/crates/secret-service), [zbus](https://crates.io/crates/zbus) e relative dipendenze | MIT o Apache-2.0 (oltre alle licenze permissive elencate in `docs/licenze-terze-parti.md`) | archivio credenziali Linux via Secret Service / D-Bus |
| [SQLite](https://www.sqlite.org) tramite `rusqlite` | dominio pubblico (SQLite), MIT (rusqlite) | gli archivi |
| [cpal](https://github.com/RustAudio/cpal) | Apache-2.0 | l'ingresso audio per la cascata |
| [minisign-verify](https://github.com/jedisct1/rust-minisign-verify) | MIT | la verifica della firma degli aggiornamenti |
| [React](https://react.dev), [TanStack Query](https://tanstack.com/query), [Zustand](https://github.com/pmndrs/zustand), [Zod](https://zod.dev) | MIT | l'interfaccia |
| [Leaflet](https://leafletjs.com) 1.9 | BSD-2-Clause, © Vladimir Agafonkin, © Leaflet contributors | la mappa |
| [topojson-client](https://github.com/topojson/topojson-client) e [world-atlas](https://github.com/topojson/world-atlas) | ISC (i dati di world-atlas derivano da [Natural Earth](https://www.naturalearthdata.com), dominio pubblico) | i confini della mappa disegnata dal programma |
| [NASA Earth Observatory](https://earthobservatory.nasa.gov): Blue Marble Next Generation e Black Marble | immagini della NASA ad uso libero con citazione della fonte (dettagli in `docs/mappe.md`) | la mappa «Terra» della pagina Satelliti e la vista «Terra» di Lorenzo (foto di giorno e luci delle citta' di notte) |
| [flag-icons](https://github.com/lipis/flag-icons) | MIT | le bandiere dei paesi |
| [IBM Plex Sans](https://github.com/IBM/plex) e [JetBrains Mono](https://github.com/JetBrains/JetBrainsMono) (pacchetti `@fontsource`) | SIL Open Font License 1.1 | i caratteri dell'interfaccia (© IBM Corp.; © The JetBrains Mono Project Authors) |

## Codice derivato da WSJT-X e JTDX (GPL-3)

Parti di Aurora sono traduzioni in Rust, con modifiche, di algoritmi di programmi GPL-3. Le traduzioni e le modifiche sono di Tiziano Cassone (IU3WJQ), dal 2025; il codice risultante e' distribuito con la stessa licenza GPL-3 (vedi `LICENSE`).

| Da | Copyright | Parti di Aurora |
|---|---|---|
| [WSJT-X](https://wsjt.sourceforge.io) | © Joe Taylor K1JT e il WSJT Development Group | messaggi a 77 bit, LDPC, modulazione e decodifica FT8/FT4 (`core/crates/ft8`, `core/crates/ft4`), JT65/JT9 (`core/crates/jt`), JTTY: atomi, impacchettatore, CRC-12, codice tail-biting, onda e ricevitore (`core/crates/jt/src/jtty`, `core/crates/mode-digi/src/jtty.rs`), Fox classico (`engine-native/src/fox.rs`), UltraFOX compatibile con SuperFox (`engine-native/src/ultrafox.rs`, `ultrafox_rx.rs`) |
| [JTDX](https://www.jtdx.tech) | © gli autori di JTDX (derivato da WSJT-X) | decodifica FT8/FT4 a piu' passate, sequenza dei QSO (`core/crates/qso-native`), regole di risposta e di chiusura |

Le tabelle e l'algoritmo del codice polare q-ario (127, 50) di SuperFox (`engine-native/src/qpc.rs`: codifica e decodifica a cancellazione successiva, da `np_qpc.c`, GPL-3) sono di © Nico Palermo, IV3NWV; le tabelle sono usate in Aurora con il suo permesso, la scrittura in Rust e' di Tiziano Cassone.

Permesso scritto di Nico Palermo, IV3NWV (27 novembre 2026), in italiano come ricevuto: «Con questo messaggio ti autorizzo ad usare le tabelle citate e contenute nel file `qpc_n127k50q128.c` nel tuo programma Aurora e solamente all'interno di esso. E' sufficiente che tu citi solo me, Nico Palermo IV3NWV.»

`hashlittle` (`engine-native/src/ultrafox.rs`) viene da `lookup3.c` di Bob Jenkins, dominio pubblico.

## PSK, RTTY, CW e SSTV (GPL-3) e satelliti

I modi testuali e l'SSTV sono scritti da capo in Rust (`core/crates/mode-digi`, `core/crates/mode-sstv`, e per l'SSTV digitale `core/crates/mode-dsstv`, da sorgenti GPL-2 o successive); da questi programmi GPL riprendono tabelle, parametri e schemi, e lo dicono nei commenti dei file. Le copie dei sorgenti, usate solo per leggere, stanno in `terze-parti/` e non entrano nell'installatore.

| Da | Copyright | Parti di Aurora |
|---|---|---|
| [fldigi](https://sourceforge.net/projects/fldigi/) 4.2.13 | © Dave Freese W1HKJ e altri (il PSK deriva da gmfsk di Tomi Manninen OH2BNS; l'inseguimento della velocità CW è di Lawrence Glaister VE7IT) | tabelle Baudot di RTTY (`rtty.rs`), tabella varicode di PSK31 (`varicode.rs`, a sua volta adattata da gmfsk), parametri dei modi PSK, RTTY e CW; nel ricevitore PSK (`psk.rs`) i coefficienti `pskcore_filter` e `raisedcosfilt`, il sincronismo sul `syncbuf`, la metrica di fase, il DCD e le misure di S/N e IMD; nel ricevitore CW (`cw.rs`) l'inseguimento della velocità a coppie punto-linea e la decodifica SOM. Olivia e Contestia (`olivia.rs`): la logica del codificatore FEC deriva dalla libreria MFSK di Pawel Jalocha (© 1999-2019, nei sorgenti di fldigi con le aggiunte di David Freese W1HKJ), riscritta in Rust. QPSK31 (`qpsk.rs`): codice convoluzionale (polinomi 0x17 e 0x19, vincolo 5), ordine dei simboli, verso delle fasi e inversione di banda laterale come in fldigi (`psk.cxx`, `viterbi.cxx`), riscritti in Rust; il decodificatore di Viterbi e' nostro. Throb e ThrobX (`throb.rs`, ThrobX di Joe Veldhuis KD8ATU, da gmfsk di Tomi Manninen OH2BNS): toni, coppie di toni, tabelle dei caratteri e inviluppi come in fldigi (`throb.cxx`), riscritti in Rust; il ricevitore e' nostro. Amtor FEC/SITOR-B (`amtor.rs`, decodificatore NAVTEX e SITOR-B di Remi Chateauneu F4ECW e Rik van Riel AB1KW in `navtex.cxx`, da JNX di Paul Lutus): tabelle del codice CCIR 476, ordine dei bit, posizioni delle due copie e fasatura come in fldigi, riscritti in Rust; il ricevitore e' nostro. MT63 (`mt63.rs`, di Pawel Jalocha SP9VRC, © 1999-2004, in fldigi con le modifiche di Dave Freese W1HKJ: `mt63base.cxx`, `dsp.cxx`, `symbol.dat`, `mt63intl.dat`): codificatore di Walsh, interleaving, modulatore a 64 portanti, filtri passabanda e ricevitore (sincronismo, demodulazione, deinterleaving e decodifica) come in fldigi, riscritti in Rust; dai sorgenti vengono la tabella della forma del simbolo e gli schemi dell'interleaving. Per le sole prove (feature `fldigi-oracle`, mai nell'installatore) i ricevitori RTTY, PSK (anche QPSK31, con `viterbi.cxx`), CW, Throb e SITOR-B (anche i trasmettitori) di fldigi si compilano da `terze-parti/fldigi` con `core/crates/mode-digi/oracle/`; MT63 (trasmettitore e ricevitore) compilando `mt63base.cxx` e `dsp.cxx` cosi' come sono |
| [MMTTY](https://github.com/n5ac/mmtty) 1.70L (LGPL-3) | © Makoto Mori JE3HHT e Nobuyuki Oba; manutenzione di Dave Bernstein AA6YQ e JA7UDE | solo per le prove (feature `mmtty-oracle`, mai nell'installatore): il ricevitore RTTY di MMTTY (classi di `Rtty.cpp`, `fir.cpp`, `CLX.cpp` copiate alla lettera in `core/crates/mode-digi/oracle/mmtty/mmtty_dsp.inc`, piu' `oracle/mmtty_rtty_rx.cpp`), che resta sotto LGPL-3 come arbitro del nostro |
| [QSSTV](https://github.com/ON4QZ/QSSTV) | © Johan Maes ON4QZ | schema del decodificatore SSTV, conversioni di colore e demodulatore (`core/crates/mode-sstv`: `decoder.rs`, `color.rs`, `demod.rs`) |
| [Dream](https://github.com/Drm-tools/dream) (GPL-2 o successive), nella versione HamDRM inclusa in QSSTV (`src/drmtx/common`) | © Volker Fischer, Alexander Kurpiers e altri, TU Darmstadt; adattamento radioamatoriale di Ties Bos PA0MBO e Cesco HB9TLK | SSTV digitale (`core/crates/mode-dsstv`): parametri dei modi A/B/E e delle bande (`params.rs`), mappa delle celle con piloti e posizioni FAC (`cellmap.rs`), tabelle QAM (`qam.rs`), dispersione di energia, CRC, codice convoluzionale con perforazione e interleaver dei bit (`coding.rs`), disposizione dei bit del FAC (`fac.rs`), modulatore OFDM (`ofdm.rs`), codifica multilivello del MSC, mappatura QAM per livelli e interleaver delle celle (`msc.rs`, da `MLC.cpp`, `QAMMapping.cpp`, `TableMLC.h`, `SymbolInterleaver.cpp`), disposizione delle trame MSC nella supertrama (`rx.rs`); riscritti in Rust, il Viterbi, la decodifica a stadi, la stima del canale e il sincronismo sono nostri |
| Dream (GPL-2 o successive) e QSSTV, trasporto dei dati: `DataDecoder.cpp`, `DABMOT.cpp` (V. Fischer; PA0MBO), `sourcedecoder.cpp`, `reedsolomoncoder.cpp`, `drmtx.cpp` (J. Maes ON4QZ; i due ultimi senza intestazione, distribuiti sotto la GPL-3 del repository), `crc16_bytewise.cpp` (T. Schorr, GPL-2 o successive) | © Volker Fischer e altri; © Johan Maes ON4QZ; © Torsten Schorr | SSTV digitale: pacchetti con CRC-16 (`packet.rs`), trasporto MOT, identificativo di trasporto e ordine di invio (`mot.rs`), formato del file Reed-Solomon e trasposizione (`rs.rs`), formato del BSR (`bsr.rs`); riscritti in Rust |
| Codificatore Reed-Solomon di [Phil Karn KA9Q](http://www.ka9q.net) (`rs.c`, 1996-1999, «GNU public license» senza numero di versione), come incluso in QSSTV | © Phil Karn KA9Q, da Robert Morelos-Zaragoza e Hari Thirumoorthy | SSTV digitale: codice RS(255,k) su GF(256) (`core/crates/mode-dsstv/src/rs.rs`), tradotto in Rust |
| [openjp2](https://github.com/Neopallium/openjp2) 0.7 (porting in Rust di OpenJPEG) e `openjp2-ctypes` | BSD-2-Clause, © Robert G. Jakabosky e gli autori di OpenJPEG (Université catholique de Louvain, CS Systèmes d'Information e altri) | SSTV digitale: codifica e decodifica JPEG2000 (`image.rs`) |
| RXAMADRM in [QSSTV](https://github.com/ON4QZ/QSSTV) (`src/drmrx`, GPL) | © M. Bos PA0MBO; QSSTV © Johan Maes ON4QZ | SSTV digitale (`core/crates/mode-dsstv`): misure a 12 kHz, lettura dei campi del FAC e controlli incrociati delle prove (deinterleaver, CRC-8, dispersione di energia, posizioni FAC, velocita' e lunghezze del MSC); le routine Numerical Recipes di quella cartella (`lubksb`, `ludcmp`, `nrutil`) non sono usate |
| [MMSSTV](https://github.com/n5ac/mmsstv) (LGPL-3) | © Makoto Mori JE3HHT; manutenzione di Dave Bernstein AA6YQ e JA7UDE | formato dell'FSK ID (frequenze, durate, caratteri da 6 bit, inizio, fine e somma di controllo: `fskid.rs`, da `OutputFSKID`, `WriteFSK` e `DecodeFSK`) e riconoscimento del modo senza VIS dal periodo delle righe (`syncdetect.rs`, da `CSYNCINT`), in `core/crates/mode-sstv`; riscritti in Rust |


I satelliti usano la libreria Rust [`sgp4`](https://crates.io/crates/sgp4) (MIT) per le orbite. I dati delle orbite (TLE) si scaricano a richiesta da [CelesTrak](https://celestrak.org), [AMSAT](https://www.amsat.org) e [SatNOGS DB](https://db.satnogs.org) (o da altri server scelti dall'utente): non sono inclusi nel programma e restano dei loro autori, secondo le condizioni dei rispettivi siti.

## Hamlib e DLL incluse nell'installatore di Windows

Nella cartella `hamlib` accanto al programma l'installatore porta, **non modificati**, i file del pacchetto Windows ufficiale di Hamlib 4.7.2 (`hamlib-w64-4.7.2.zip` dalle release di https://github.com/Hamlib/Hamlib, SHA-256 verificato dallo script `scripts/prepara-hamlib.ps1`; in alternativa copiati da JTDX o WSJT-X): `rigctld.exe`, `rigctl.exe`, `libhamlib-4.dll`, `libusb-1.0.dll`, `libwinpthread-1.dll`. Versione e SHA-256 sono in `hamlib\VERSIONE.txt`.

| Componente | Licenza | Sorgenti |
|---|---|---|
| [Hamlib](https://hamlib.github.io), libreria (`libhamlib-4.dll`, driver delle radio) | GNU LGPL 2.1 o successiva | https://github.com/Hamlib/Hamlib (stessa versione/commit di `VERSIONE.txt`) |
| Hamlib, programmi (`rigctld`, `rigctl`) | GNU GPL 2.0 o successiva (ridistribuiti secondo la GPL-3.0 di Aurora) | idem |
| [libusb](https://libusb.info) (`libusb-1.0.dll`) | GNU LGPL 2.1 o successiva | https://github.com/libusb/libusb |
| libwinpthread (MinGW-w64) | licenza permissiva in stile MIT, © 2011 mingw-w64 project | https://www.mingw-w64.org |

Aurora lancia `rigctld` come programma a parte e gli parla su TCP. Si possono sostituire i file con altre versioni compatibili (LGPL). I testi delle licenze (`LGPL-2.1.txt`, `GPL-3.0.txt`, `libwinpthread-licenza.txt`) e `LEGGIMI-HAMLIB.txt` sono nella stessa cartella; dettagli in `docs/cat-radio.md`.
**VSPE** (Eterlogic) e i suoi driver sono software di terzi con licenza propria: Aurora non li include ne' li modifica.

## Dati e servizi esterni

- **Sfondo della mappa** (facoltativo, si spegne con «Sfondo reale»): tessere *National Geographic World Map* di **Esri** (`server.arcgisonline.com`), con l'attribuzione «© Esri — National Geographic, Esri, DeLorme, NAVTEQ, UNEP-WCMC, USGS, NASA, ESA, METI, NRCAN, GEBCO, NOAA, iPC» mostrata sulla mappa. Le tessere restano soggette ai termini di Esri; non sono incluse nel programma.
- **PSK Reporter** (`pskreporter.info`) e **hamqsl.com** (dati di N0NBH): facoltativi, spenti di default, solo lettura; i dati restano dei loro autori.
- **cty.dat** (elenco dei prefissi e dei paesi DXCC) di Jim Reisert AD1C, <https://www.country-files.com>: incluso nel programma, scaricato a ogni versione dagli script di compilazione. Il file e' distribuito liberamente dal suo autore; Aurora non lo prende da nessun altro programma.
- **JTDX** e **WSJT-X** come programmi: Aurora puo' anche comandarli dall'esterno (UDP e accessibilita' di Windows); appartengono ai rispettivi autori.
- **Decodium** (GPL-3.0): studiato come ispirazione (`docs/confronto-decodium.md`), nessun suo codice e' stato copiato.
- **Microsoft Edge WebView2**: usato dal programma Windows per mostrare la finestra; non incluso (e' un componente di Windows).

I testi completi delle licenze MIT, Apache-2.0, BSD, ISC e OFL sono nei sorgenti di ciascun pacchetto (cartelle `node_modules/<pacchetto>` e `~/.cargo/registry`).
