# Aurora — Multimode Ham Radio Station

[![Download](https://img.shields.io/github/downloads/wifi75/Aurora/total?label=Download&color=2ea44f&logo=github)](https://github.com/wifi75/Aurora/releases)
[![Senza virus](https://img.shields.io/badge/Senza%20virus-0%20segnalazioni-2ea44f?logo=virustotal&logoColor=white)](https://www.virustotal.com/gui/file/863f1515768af8a8d025c28edd7cf228e744abaa07862b547093f40dab6a3c17)
![Visite](https://visitor-badge.laobi.icu/badge?page_id=wifi75.Aurora&left_text=Visite&left_color=%23555&right_color=%238e7bff)
[![Dona](https://img.shields.io/badge/Dona-PayPal-00457C?logo=paypal&logoColor=white)](https://www.paypal.com/donate/?hosted_button_id=MY55Q6GDQEH8L)
[![Piattaforma](https://img.shields.io/badge/Piattaforma-Windows%20%7C%20Linux%20%7C%20Raspberry%20Pi%20%7C%20macOS-0078D4?logo=windows&logoColor=white)](https://github.com/wifi75/Aurora/blob/main/docs/linux.md)
[![Linux](https://github.com/wifi75/Aurora/actions/workflows/linux.yml/badge.svg)](https://github.com/wifi75/Aurora/actions/workflows/linux.yml)
[![macOS](https://github.com/wifi75/Aurora/actions/workflows/macos.yml/badge.svg)](https://github.com/wifi75/Aurora/actions/workflows/macos.yml)
[![Windows](https://github.com/wifi75/Aurora/actions/workflows/windows.yml/badge.svg)](https://github.com/wifi75/Aurora/actions/workflows/windows.yml)
[![Rust](https://img.shields.io/badge/Rust-1.100%20%C2%B7%20edition%202024-000000?logo=rust&logoColor=white)](https://www.rust-lang.org)
[![Axum](https://img.shields.io/badge/API-Axum%200.8-1A1A1A)](https://github.com/tokio-rs/axum)
[![Tokio](https://img.shields.io/badge/Async-Tokio%201.54-1A1A1A)](https://tokio.rs)
[![SQLite](https://img.shields.io/badge/DB-SQLite-003B57?logo=sqlite&logoColor=white)](https://www.sqlite.org)
[![Tauri](https://img.shields.io/badge/Desktop-Tauri%202-24C8DB?logo=tauri&logoColor=white)](https://tauri.app)
[![React](https://img.shields.io/badge/UI-React%2019-61DAFB?logo=react&logoColor=black)](https://react.dev)
[![TypeScript](https://img.shields.io/badge/TypeScript-7.0-3178C6?logo=typescript&logoColor=white)](https://www.typescriptlang.org)
[![Vite](https://img.shields.io/badge/Build-Vite%208-646CFF?logo=vite&logoColor=white)](https://vite.dev)
[![WebGPU](https://img.shields.io/badge/Waterfall-WebGPU%20%2B%20WebGL2-005A9C)](https://developer.mozilla.org/docs/Web/API/WebGPU_API)
[![Lingue](https://img.shields.io/badge/Lingue-8-FF5C7A)](app/src/i18n)
[![Test](https://img.shields.io/badge/Test-3111%20Rust%20%C2%B7%202528%20UI-3FD6C8)](#sviluppo)
[![SemVer](https://img.shields.io/badge/SemVer-2.0.0-3F4551)](https://semver.org/lang/it/)
[![Keep a Changelog](https://img.shields.io/badge/Changelog-Keep%20a%20Changelog-E05735)](CHANGELOG.md)
[![Manutenzione](https://img.shields.io/badge/Mantenuto-s%C3%AC%20(2026)-brightgreen)](CHANGELOG.md)
[![Licenza](https://img.shields.io/badge/Licenza-GPL--3.0-blue)](LICENSE)

*Dedicato ad Aurora, mia figlia: la luce da cui prende il nome questo programma.* ♥

**Italiano** · [English](README.md) · [Deutsch](README.de.md) · [Français](README.fr.md) · [Español](README.es.md) · [Português](README.pt.md)

🌐 **[Sito](https://aurora.iu3wjq.com/it/)**

📘 **Manuale:** [manuale PDF (italiano)](https://aurora.iu3wjq.com/manuals/aurora-manual-it.pdf) · [guide online](https://aurora.iu3wjq.com/it/docs/) · dentro Aurora: menu **Guida** (`#/guida`).

> 🙏 **Un grazie speciale a ON7KEC (Luc)**: l'impegno nel provare a fondo ogni versione, insieme alle sue idee, all'aiuto, ai consigli e alla ricerca dei difetti, è un grande aiuto per portare Aurora dov'è oggi. Vedi [SOSTENITORI.md](SOSTENITORI.md).

> ### Scarica Aurora
> [![Download](https://img.shields.io/badge/Download-Aurora--Setup.exe-1E90FF?logo=windows&logoColor=white)](https://github.com/wifi75/Aurora/releases/latest/download/Aurora-Setup.exe) [![Download](https://img.shields.io/badge/Download-Aurora--Linux--x86__64.AppImage-FCC624?logo=linux&logoColor=black)](https://github.com/wifi75/Aurora/releases/latest/download/Aurora-Linux-x86_64.AppImage) [![Download](https://img.shields.io/badge/Download-Aurora--Linux--amd64.deb-A81D33?logo=debian&logoColor=white)](https://github.com/wifi75/Aurora/releases/latest/download/Aurora-Linux-amd64.deb) [![Download](https://img.shields.io/badge/Download-Aurora--macOS.dmg-000000?logo=apple&logoColor=white)](https://github.com/wifi75/Aurora/releases/latest/download/Aurora-macOS.dmg) [![latest](https://img.shields.io/github/v/release/wifi75/Aurora?label=latest)](https://github.com/wifi75/Aurora/releases/latest)
>
> La versione 0.11.284 è stata analizzata con [VirusTotal](https://www.virustotal.com) (circa 70 antivirus) e Windows Defender: nessun antivirus la segnala ([risultato](https://www.virustotal.com/gui/file/863f1515768af8a8d025c28edd7cf228e744abaa07862b547093f40dab6a3c17)).
>
> **[Installatore per Windows (ultima versione)](https://github.com/wifi75/Aurora/releases/latest/download/Aurora-Setup.exe)** · [Pagina dell'ultima release](https://github.com/wifi75/Aurora/releases/latest)
>
> [![Linux](https://img.shields.io/badge/Guida-Linux-E95420?logo=ubuntu&logoColor=white)](https://github.com/wifi75/Aurora/blob/main/docs/linux.md)
>
> 🐧 **[Linux (non provata dall'autore, senza assistenza): AppImage, .deb o compilazione con un comando](https://github.com/wifi75/Aurora/blob/main/docs/linux.md)**
>
> 🍓 **[Raspberry Pi / ARM a 64 bit: Aurora-Linux-aarch64.AppImage e Aurora-Linux-arm64.deb](https://github.com/wifi75/Aurora/blob/main/docs/raspberry.md)** — consigliata la Raspberry Pi 5 con 4 GB o più; la Pi 4 è al limite; serve un sistema a 64 bit. Non ancora provata su una Raspberry vera.
>
> 🍎 **[macOS (non provata dall'autore, senza assistenza): Aurora-macOS.dmg per Apple Silicon e Intel](https://github.com/wifi75/Aurora/releases/latest/download/Aurora-macOS.dmg)** — non firmata da Apple: al primo avvio tasto destro › Apri (oppure `xattr -cr /Applications/Aurora.app`). Per il CAT installa Hamlib con `brew install hamlib`. Gli aggiornamenti si installano dall’app («Installa e riavvia»), come su Windows: tieni Aurora in Applicazioni, non aperta dal .dmg; al primo avvio dopo un aggiornamento macOS potrebbe chiedere di nuovo conferma, perché Aurora non è firmata da Apple.

Stazione radioamatoriale multimodo di nuova concezione (FT8, FT4, JT65, JT9, JT4, Q65, MSK144, FST4, FST4W, WSPR, JTTY, PSK31/PSK63, RTTY, CW, Olivia, Contestia, SSTV e satelliti): interfaccia d'impatto, automazione dei QSO e controllo remoto da telefono. Ha un motore proprio di decodifica e trasmissione; Aurora è cervello, motore e schermo.

Progettazione e sviluppo: Tiziano Cassone (IU3WJQ)

## Stato

Versione 1.6.16: motore proprio multimodo (FT8, FT4, JT65 A/B/C, JT9, JT4 A–G, Q65, MSK144, FST4, FST4W, WSPR e JTTY) con ricezione e trasmissione, CAT per tutte le radio e display della radio, più le pagine PSK31/PSK63, RTTY, CW, Olivia, Contestia (e SSB per il log e i contest in fonia), SSTV e Satelliti.

- **1.6.16**: ricevitore RTL-SDR in BETA (Impostazioni › SDR (beta), spento di fabbrica, non ancora provato con una chiavetta vera: cerchiamo tester); SSTV: nuovo modo MP73; WSPR: paese giusto di chi trasmette; Cat4OM: VFO B sul display della radio (#196); telefono: associazione conservata se il browser perde il cookie; voce del menu scelta e righe colorate piu' leggibili; correzioni di bug minori.
- **1.6.15**: nuova opzione «Righe compatte» (Impostazioni › Aspetto › Lista e unità, spenta di fabbrica) per liste dei messaggi più basse e senza linee di separazione; cinque pagine nuove e semplici nella Guida (primo collegamento in FT8, collegare la radio, prima foto SSTV, glossario, vedere e sentire meglio) e correzioni della Guida; il testo del comando di macro <TUNE> dice come funziona davvero; correzioni minori.
- **1.6.14**: FT8: il doppio clic su una riga DXpedition «A RR73; B <DX> rpt» chiama il DX tra < >, come WSJT-X (#193); Attività di banda tiene l’ultimo messaggio della stazione del QSO con «Messaggi del QSO solo nella Finestra RX» acceso (#193); nuova pagina della Guida «Il mio primo QSO in CW» e pagine delle macro e del CW più semplici; Log: colonna Paese vuota riempita da cty.dat; correzioni minori.
- **1.6.13**: Attività di banda: la stazione chiamata non sparisce più dall'elenco (#193); FT8: i messaggi con /R si scartano fuori dai contest, come in WSJT-X (#193); testo leggibile sulle righe colorate da un programma collegato; SSTV: visore delle foto ordinato, «Nuova / Pulisci tutto» con conferma, frequenza della banda in uso invece che sempre i 20 m, FSK ID finale tenuto nei modi lenti, 17 foto di esempio nuove; correzioni di bug minori.
- **1.6.12**: Scostamento di frequenza per i transverter (impostazioni Radio, spento di fabbrica); NAVTEX in sola ricezione nella pagina dei modi testuali (#191); FT8: false decodifiche «CQ NOMINATIVO/R LOCATORE» scartate come in WSJT-X (#193); SSTV, anteprima di Trasmetti ridisegnata tornando da Ricevi (#189); correzioni di bug minori.
- **1.6.11**: Cascata più leggera sui PC con pochi processori: con «PC lento» acceso o quando la cascata resta indietro si calcola in modo più leggero, la decodifica riceve sempre tutto l’audio (#186); correzioni minori.
- **1.6.10**: SSTV, scheda Trasmetti con la disposizione di Ricevi: anteprima grande, striscia di spettro e cascata sotto, riquadri spostabili e «Ripristina disposizione» (#189); Guida aggiornata; correzioni minori.
- **1.6.9**: Satelliti: il Doppler non sposta più la radio a pagina chiusa (#190); FM dati automatico solo su 144.500 (#188); SSTV, scheda Trasmetti: pulsante «Dimensione reale» (#189); pacchetto di assistenza con le impostazioni della Sequenza (#182); correzioni minori.
- **1.6.8**: SSTV, scheda Trasmetti: «+ Foto ricevuta» prende sempre l'ultima foto arrivata; anteprima della composizione più grande su schermo largo (#189); correzioni minori.
- **1.6.7**: solo la finestra RX tiene i messaggi del DX ad altri, Attività di banda e telefono come nella 1.6.5 (#173); riconosciuti i messaggi a noi con nominativi composti; finestra Trasmissione: «Collegato/✔» aggiornato dopo ogni QSO, conferme con la cartolina QSL senza Club Log, segno LoTW più stabile (#187); Guida dello Split corretta; niente falsi pacchetti «crash» su Windows; correzioni minori.
- **1.6.6**: finestra RX: le righe della stazione chiamata dirette ad altri non spariscono più alla nostra trasmissione successiva (#173); finestra Trasmissione: il segno «LoTW» del DX viene solo dall'elenco ARRL e solo per il mittente (#187); «FM dati sulle frequenze FM»: le chiamate SSTV 144.500 e 432.500 MHz contano come FM (#188); correzioni minori.
- **1.6.5**: opzione, spenta di fabbrica, per vedere nella finestra Trasmissione se il DX usa LoTW e se è già collegato o confermato (#187); opzione, spenta di fabbrica, per continuare a chiamare nel pile-up con il solo interruttore Tx/Rx Split (#182); niente più falsi pacchetti «crash» dopo un aggiornamento; più leggero in CPU e memoria.
- **1.6.4**: con «Split: Radio», se la radio non accetta lo split Aurora non trasmette in quel periodo (avviso «Trasmissione annullata: split non applicato») e riprova al periodo dopo; con Hamlib controlla anche che la radio sia davvero in split.
- **1.6.3**: clic sulle cifre della frequenza in alto a destra per scriverla, rotellina del mouse sulla cifra (opzione spenta di fabbrica); opzione, spenta di fabbrica, per mettere la radio in USB dati passando a un modo digitale, con Hamlib e TCI (#173).
- **1.6.2**: la Finestra RX conserva le righe (#173); Lorenzo si chiude togliendo la spunta e con la X si nasconde, riaprendosi subito; pillole «non confermato = nuovo» nel Filtro di Attività di banda (#183); Attività di banda non si svuota più con lo split (#185); scheda del nominativo stabile e stima dei gradi dal centro del paese facoltativa (#184); split e TCI verificati prima di trasmettere; Wait and Call resta armato dopo uno stop per QRM, «DE <call> 73» avvia la chiamata, QRZ con direzione, Tx fino al 73 facoltativo per MSK144/Q65. Provato con le prove automatiche, non ancora in aria.
- **1.6.1**: Lorenzo si apre appena metti la spunta, la Terra si rimpicciolisce con la rotellina, finestra spostabile, barra in ordine, radar e plancia nell’area libera, fascio del radar che gira sempre; cascata in modalità compatibile (senza scheda grafica) quando WebGPU e WebGL2 non funzionano (#182).
- **1.6.0**: Lorenzo – Ham Radio Alert, finestra degli avvisi facoltativa (spenta di fabbrica) con Terra NASA, radar del fascio e plancia dei premi, elenchi di desiderati e ignorati, regole per tipo per suono, voce, popup e telefono, stati USA e province canadesi, attivita' per banda e indici solari; FM dati scritto da solo sulle frequenze FM (opzione, #180); i tre tastini del CQ del Tx6 sono modificabili; la cascata riprova da sola invece di restare spenta (#182). Provato con prove automatiche, non ancora in onda.
- **1.5.9**: la scheda Trasmetti dell'SSTV mostra spettro e cascata del segnale in uscita; vista «Pulita» in diretta in ricezione e grafico di sintonia analogico piu' reattivo; la ricezione si chiude subito a fine segnale; «Salva» della foto pulita corretto; riquadri SSTV a griglia e menu laterale piu' largo; modi FM e FM dati scritti nella radio (#180); avviso «nessuna radio collegata» una volta sola (#179); menu dei filtri del cluster di nuovo visibili; uscita HamDRM piu' forte di 1,5 dB. Provato con prove automatiche, non ancora in onda.
- **1.5.8**: autospot POTA opzionale per gli attivatori; nella caccia POTA si puo' richiamare chi ha cambiato parco; colori dei nominativi da JTAlert e richieste UDP piu' tolleranti. Provato con prove automatiche, non ancora sul campo.
- **1.5.7**: riquadro di sintonia per l'SSTV digitale (HamDRM) con spettro, cascata e marcatori dei piloti; menu e contenuto SSTV al centro con la finestra larga; vista «Pulita» corretta; strisce delle miniature con freccette; interruttori accesi piu' visibili; AUTO del livello d'ingresso sale anche con volume molto basso.
- **1.5.6**: pagina SSTV con menu laterale unico (Trasmetti | Ricevi, frequenza in kHz, modo, vista, invio), una sola riga di stato, immagine 4:3, riquadri spostabili e ridimensionabili con «Ripristina disposizione», ascolto sempre acceso; indirizzo CI-V anche in esadecimale (B2, B2h, 0xB2).
- **1.5.5**: compositore SSTV con macro, livelli riordinati col trascinamento, livelli nascosti e foto ricevuta trascinata; istogramma di sintonia SSTV piu' chiaro; barra di trasmissione SSTV su una riga; SSTV digitale (HamDRM) compatibile con QSSTV e EasyPal, con spie di ricezione e opzioni avanzate; modificatore del CQ in FT8/FT4 con tre scelte rapide; «Inserisci QSO» dei Digimodi con campi extra, Salva e Pulisci; «Pulita» in SSTV non rovina piu' le immagini buone.
- **1.5.1–1.5.4**: QSL Manager in una finestra a parte (secondo schermo); cartoline dei messaggi con collegamento visibile e cliccabile; SSTV digitale solo sulle frequenze IARU R1; all’avvio una locandina per le donazioni (al massimo 4 volte, mai durante TX o QSO, mai sul telefono). 1.5.3: messaggi dell'autore firmati con 20 grafiche, icona, più pulsanti e «Non mostrare più» (in Aurora e nel tray); log SSTV con la frequenza giusta; attività di banda WSPR/FST4W con i filtri; modo della radio dallo spot anche con Cat4OM, TCI e OmniRig. 1.5.4: la cartolina dell’aggiornamento non mostra più «connessione non privata» nelle reti aziendali.
- **Stazione**: elenco dei messaggi come in JTDX (paese con bandiera, distanza, righe colorate per tipo, nominativo chiamato e chiamate verso di te in evidenza), cascata WebGPU/WebGL2 con le barre Rx/Tx trascinabili, Tx1–Tx6 con la fase del QSO, barra di bande e modo (FT8/FT4) con cambio dalla pagina.
- **Coda dei chiamanti**: tasto destro su una stazione che chiama la mette in coda (sigla «IN CODA» con il posto) e a QSO registrato Aurora risponde alla prima; l'interruttore «Risp. a tutti» accoda da solo chi ti chiama; «Canc DX» ferma subito la trasmissione. Solo motore proprio.
- **Modi**: dal selettore FT8, FT4, JT65 (sottomodi A/B/C con media dei periodi, per l'EME), JT9, JT4 (A–G), Q65, MSK144 (5/10/15/30 s e messaggi «Sh»), FST4 e FST4W (periodi da 15 s a 30 min), WSPR-2 (beacon con percentuale di Tx), JTTY (tastiera a tastiera in 4-GFSK a 31,25 baud, trame da 1,888 s, con pulsanti Run / S&P / Chat e macro F1-F8; etichette dei nominativi sulla cascata, un clic imposta DX Call e, a scelta, la frequenza Tx; da WSJT-X 3.3.0), più le pagine PSK31/PSK63, RTTY, CW, Olivia, Contestia, SSTV, WEFAX (cartine meteo, solo ricezione) e Satelliti (tracciamento, Doppler, rotore); interruttore «JT65+JT9» per decodificarli insieme (dopo il cambio di modo servono da uno a due minuti); Fox/Hound (anche UltraFOX) con salti di frequenza e «Filtro» (decodifica solo ±60 Hz attorno a Rx, ±290 Hz in Hound, in FT8); Modo SWL come JTDX. Stato e parita' con JTDX in `docs/2026-10-26-jt65-jt9.md`.
- **SSB e contest in fonia**: modo SSB con vista a tre colonne (log, inserimento QSO su un rigo, DX Cluster) e contest in fonia; barra delle bande dirette con le frequenze IARU R1.
- **Macro e rotore**: barra delle macro con ingranaggio, righe Ctrl/Shift e carattere dei pulsanti a scelta; rotore più piccolo e mobile, comandabile con un clic sulla rosa dei venti.
- **Log del contest**: il log del contest mostra lo scambio inviato e ricevuto (seriale, stato o sezione) in due colonne scelte con la matita; la guida del primo avvio non mostra piu' gli avvisi della stazione mentre la si compila.
- **Pacchetto di assistenza**: il pacchetto che Aurora manda a chi la sviluppa porta ora i comandi mandati alla radio con le risposte, impostazioni e stato della radio, il PC, l'audio, la finestra, gli ultimi errori della pagina e un riassunto del registro (sempre senza dati personali); sulle Icom senza modo dati in Hamlib (IC-756PRO) Aurora non toglie piu' la radio da USB-D.
- **Icom IC-756PRO**: con Hamlib la radio non finisce più sul VFO B dopo il riavvio di Aurora (il VFO B non si legge più se la radio non dice su che VFO è).
- **QSO e comandi**: il PTT non scatta e si spegne più a fine QSO quando l'ultimo messaggio del DX è decodificato in ritardo (la trasmissione già partita si lascia finire, come in WSJT-X) e i pulsanti della finestra Comandi mostrano tutto il bordo inferiore.
- **Logger32**: la Guida spiega la mappa UDP (porta 2237), come aprirla e la diagnosi.
- **RTTY**: scelta «Diddle in attesa» (acceso di base): il tasto RX/TX in basso mette in trasmissione anche a casella vuota e manda il diddle come MMTTY e fldigi; si spegne dalle impostazioni.
- **CW via TCI**: nuova uscita CW «TCI (CWX della radio)», con il comando TCI `cw_macros` (Flex, ExpertSDR).
- **WSPR e FST4W**: beacon con potenza, «Tx Pct» e invio facoltativo degli spot a WSPRnet, spento di fabbrica. Tutto è in Impostazioni › Modi › WSPR · FST4W; le opzioni di decodifica di WSJT-X sono in Impostazioni › Modi › FT8 · FT4 › Decodifica (e nelle pagine JT65 · JT9 · FST4 e VHF · EME).
- **Comandi come JTDX**: AutoSeq, 1 QSO, Risp B4, Bypassa, Salta Tx1, Periodo Tx, AutoTX, Abilita Tx, Tx/Rx Split, frequenze Tx/Rx con copia, Canc DX; il doppio clic su un messaggio imposta il DX, sceglie il messaggio da cui partire e accende Abilita Tx, così Aurora lo chiama nel periodo giusto (opzione «Doppio clic: rispondi alla stazione» in Impostazioni › Modi › FT8 · FT4 › Messaggi e filtri; spenta, il doppio clic seleziona soltanto). AutoTX: accendendolo si accende anche Abilita Tx, e a QSO finito il CQ riparte da solo solo se è acceso.
- **Trasmissione**: CQ, messaggio libero, frequenza Tx, livello Pwr verticale, STOP TX sempre attivo (discreto a riposo, pieno in trasmissione); il tasto Esc fa lo stesso (spegne le Automazioni e Abilita Tx; AutoTX e AutoSeq restano come sono). Non ha opzioni: è sempre abilitata (restano STOP TX, i tetti e le automazioni spente di base).
- **Automazioni**: risposte ai CQ con novità, partono spente e in prova a vuoto, con tetti, dead-man e STOP.
- **Impostazioni per argomento**: un albero con cinque famiglie (Stazione, Modi, «Log, cluster e servizi», Aspetto e avvisi, Accesso e assistenza) più la pagina Informazioni, con pagine come Radio (CAT e PTT), Cascata, Sequenza, Log e servizi e Programmi collegati; ricerca su tutte le voci, errori mostrati accanto al campo.
- **Otto lingue** (italiano, inglese, tedesco, francese, spagnolo, portoghese, olandese, russo) e un tooltip su ogni controllo.
- **Guida e statistiche**: guida in-app breve nelle sette lingue; pagina Statistiche con premi, QSO per banda e paesi mancanti; i tuoi messaggi trasmessi compaiono come righe `Tx`.
- **DX Cluster, orologio, log**: finestra DX Cluster (server telnet pubblici o propri; se sono tutti giù, spot dal web da DX Summit o HamQTH; doppio clic = la radio va sulla frequenza dello spot; Split DX: con «UP 5», «5UP» o «QSX» nel commento il doppio clic mette la radio in split sul VFO B; colonna Modo anche per CW e SSB, dal band plan IARU Regione 1 quando il commento non lo dice), client NTP con indicatore dell'orologio, finestra Log di Log4OM2 in sola lettura.
- **Strumenti della stazione**: livello dell'audio in ingresso con cursore e AUTO sul volume di registrazione di Windows, storico dei messaggi ricevuti (30 giorni, ricercabile), spot del cluster sulla cascata, diagnosi automatica (orologio, audio, nominativo), pagina Propagazione con PSK Reporter e hamqsl.com (**accesi di fabbrica, si spengono quando vuoi**) e la Mappa DX (sotto).
- **Mappa DX** (alla GridTracker): 15 sfondi, notte automatica, linea grigia con i crepuscoli, Sole e Luna, stazioni in onda colorate che sbiadiscono, linee ad arco animate, quadrati lavorati e confermati per banda e modo, clic con quadrato, distanza, paese e zone CQ/ITU, propagazione con mappa di calore PSK Reporter e linee verso chi ti riceve, linee «Chi chiama chi» personalizzabili, quadrati in onda QSX/CQ/CQDX/QRZ con legenda; si stacca su un altro schermo.
- **Radio**: display della radio in alto con il display esteso (secondo VFO, strumenti, PRE/ATT, AGC, NB/NR/notch, guadagni, RIT/XIT), ogni voce accendibile in Impostazioni › Stazione › Radio (CAT e PTT); la cascata segue la larghezza del filtro della radio letta col CAT; un rigctld rimasto orfano si chiude da solo; su Windows «Ripristina Hamlib» riscarica rigctld se l'antivirus lo toglie.
- **DXpedition**: calendario NG3K (Servizi online, spento di base) accanto ai CQ: in onda, sentite adesso, in arrivo e storico; accanto al paese la via QSL (LoTW, OQRS, manager).
- **Impostazioni**: albero di famiglie e pagine con ricerca, «?» con la spiegazione su ogni voce, pagina Informazioni (versione, autore, licenza, collegamenti). Si aprono solo dal PC dove gira Aurora (finestra del programma o localhost), non da un telefono o da un altro dispositivo collegato all'indirizzo IP.
- **Telefono**: PWA sulla stessa rete, con la pagina Stazione a schede e pulsanti da dito (schermi fino a 640 px); associazione con codice (durata decisa da te) oppure accesso senza codice per le prove.
- **Log e integrazioni**: invio diretto a Wavelog/Cloudlog, ClubLog, QRZ.com e LoTW (TQSL); integrazioni UDP con multicast e opzioni per programma, XML di N1MM; pagina di esportazione ADIF con «Salva con nome».
- **Da WSJT-X 3**: decodifica a7/a8 e FT8 multithread, Wait and Reply/Call, cambio banda automatico, full duplex, verifica della Fox (OTP), blocco della Tx via UDP, stop con ROS alto, messaggi non codificabili bloccati, filtri di WSJT-X 3, Hamlib 4.7.2.
- **OmniRig e Cat4OM**: OmniRig si comanda direttamente via COM come WSJT-X (niente PowerShell, niente «accesso negato», PTT più veloce); Cat4OM nativo, Aurora e Log4OM comandano la stessa radio insieme (gruppo e porta trovati da soli dalla porta di gestione 17300, come Decodium) (Impostazioni › Stazione › Radio (CAT e PTT)); split Rig/Fake It anche con OmniRig e TCI; ritardo Tx regolabile (0-0,5 s); se la porta COM è occupata, Aurora dice da quale programma.
- **Decodificatori allineati a WSJT-X 3.3**: FT8 (precedenza alla frequenza Rx, OSD 4 per le risposte del QSO, analisi a priori per /P e nominativi composti), FT4 (ricerca dei candidati di WSJT-X), Q65 (media con la lista del QSO, correzione della deriva) JT65/JT9 (soglie di WSJT-X, finestra Rx), MSK144, FST4/FST4W e WSPR.
- **JTTY** (da WSJT-X 3.3.0): chat da tastiera a tastiera in 4-GFSK a 31,25 baud con trame da 1,888 s, tra i Digimodi, con pulsanti Run / S&P / Chat e macro F1-F8. I nominativi dei CQ e dei «CALL:» compaiono come etichette sulla cascata; un clic imposta DX Call e, a scelta, la frequenza Tx. Da provare in onda con WSJT-X 3.3.0; il ricevitore è semplificato.
- **Allineamento a WSJT-X 3.3.0 beta 11**: WSPR (OSD più affidabile e quinta prova nel recupero dei segnali deboli), TCI (split gestito con più robustezza) e Q65 EME con Cabrillo dal log ADIF.
- **«Bande aperte»**: PSK Reporter in tempo reale su collegamento cifrato (TLS, acceso di fabbrica, si spegne in Impostazioni › Servizi online), colonna dell'azimut su ogni riga, ricollegamento automatico se il server tace e credito a PSK Reporter con il link a pskreporter.info.
- **Installatore in sette lingue** (italiano, inglese, tedesco, francese, spagnolo, portoghese, olandese); l'interfaccia è in otto lingue: olandese e russo sono prime versioni, da far rivedere.
- **Display e cluster**: display della radio in stile Yaesu FT-2000 e Icom IC-7610; DXpedition NG3K evidenziate nel DX Cluster con il colore che scegli; anteprima dal vivo della cascata nelle impostazioni; diagnostica dei crash sempre accesa.
- **Contest (beta)**: pagina dedicata con 23 contest FT8/FT4 e VHF (regolamenti e date di ogni anno) più uno «Personalizzato» che imposti tu, sequenza contest come WSJT-X, doppi, punti, moltiplicatori e punteggio previsto in diretta, categoria e operatori, log con Cabrillo, EDI e ADIF.
- **Contest dei modi testuali (RTTY, PSK, CW)**: 90 contest ancora organizzati, ognuno un file `.contest` leggibile con le regole del suo regolamento (`[Score]`, piu' `[Script]` chiuso per i casi speciali) e le sue macro; punteggio, doppi, moltiplicatori mancanti e valore del nominativo mentre lo scrivi; importa ed esporta un contest (.zip) per condividerlo. Comandi come `<PREVNRS>` e `<QSOBEFORETIME>` vengono dal log del contest; Aurora non avvia mai programmi esterni (`<EXEC:...>` si toglie). Copia automatica giornaliera di impostazioni, log, macro e contest in `copie-automatiche` (ultime 28).
- **UltraFOX**: implementazione propria in Rust con il codice polare AQP-127 (implementazione di Tiziano Cassone IU3WJQ; tabelle e algoritmo di Nico Palermo IV3NWV, usati con il suo permesso), compatibile con SuperFox di WSJT-X (trasmissione e ricezione). Funzione sperimentale.

Cosa manca: `docs/mancante.md`. Esiti delle prove con JTDX: `docs/fase0-rapporto.md`.

## Installazione (Windows)

Il modo piu' semplice: l'installatore `Aurora_X.Y.Z_x64-setup.exe` (programma con vassoio, avvio con Windows e aggiornamenti firmati). Come si installa, dove stanno i dati e come si fa un rilascio: `docs/installer-windows.md`.

**Requisiti** (indicativi, in corso di verifica): Windows 10 o 11 a 64 bit. Minimo per FT8 e CW a canale singolo: processore a 2 core e 4 GB di memoria. Consigliato per BIGScan (decodifica di tutta la banda) e CW con il filtro largo da 1000 Hz su una banda affollata: 4 core e 8 GB. Misurato su un processore da tavolo recente, i ricevitori CW usano circa il 2% di un core e BIGScan con 30 stazioni CW circa il 14% (`docs/prestazioni-cw.md`); sui PC lenti o che si scaldano il Risparmio energia riduce BIGScan da solo (Guida, «PC lento o che si scalda»).

## Avvio rapido (Windows)

```
.\scripts\avvia-sviluppo.ps1 -Motore
```

Avvia il core (porta 8787) e l'interfaccia (porta 5173) in una sola tab di Windows Terminal; con `-Motore` usa il motore di Aurora sulla scheda audio (`-Audio "USB Audio"` per sceglierla). Apri la pagina **dall'indirizzo IP del PC** (per esempio `http://192.168.1.225:8787`), non da `localhost`: è lo stesso indirizzo che usa il telefono.

Per avere anche la cascata imposta `AURORA_AUDIO_DEVICE` (parte del nome dell'ingresso audio, per esempio `USB Audio`): senza, la cascata resta vuota.

Per servire l'interfaccia compilata dal core (senza il server di sviluppo): `cd app && npm run build`, poi avvia Aurora con `AURORA_UI_DIR=app\dist` e `AURORA_BIND=0.0.0.0:8787`.

### Collegare un telefono

```
.\scripts\associa-telefono.ps1 -Porta 8787
```

Mostra un codice di 8 cifre e un QR; il codice vale per il tempo che decidi in Impostazioni › Accesso e assistenza › Smartphone (predefinito 10 minuti), è monouso e si blocca dopo cinque tentativi sbagliati. Nessuna password: l'accesso è per dispositivo associato e si revoca dall'elenco.

Durante le prove si può accendere l'**accesso senza codice** (Impostazioni › Accesso e assistenza › Smartphone, oppure `AURORA_OPEN_ACCESS=1`): vale solo per chi è sulla rete di casa, mai per internet o proxy, e dal PC si spegne in qualunque momento.

### CAT: la radio per tutti i modelli

In Impostazioni › Stazione › Radio (CAT e PTT) si sceglie come comandare la radio (frequenza, modo, PTT, split): **Hamlib** tramite `rigctld` (oltre 300 modelli, la scelta di base) OmniRig (direttamente via COM) o Cat4OM nativo; anche TCI, FT-991 Link e Ham Radio Deluxe (HRD Rig Control). Profili con nome, rilevamento della radio e stato in tempo reale. Guida per l'utente e prove con la radio vera in `docs/cat-radio.md`.

## Configurazione

Variabili d'ambiente (elenco completo in `.env.example`): `AURORA_BIND`, `AURORA_DATA_DIR`, `AURORA_UI_DIR`, `AURORA_ENGINE` (`native` o `sim`), `AURORA_UDP_LISTEN`, `AURORA_UDP_FORWARD`, `AURORA_AUDIO_DEVICE`, `AURORA_HISTORY_DAYS`, `AURORA_CTY_PATH`, `AURORA_WORKED_ADIF`, `AURORA_RIG` (`none`, `omnirig`, `hamlib`), `AURORA_RIGCTLD`, `AURORA_EXPORT_UDP`, `AURORA_EXPORT_FILE`, `AURORA_TX_POWER`, `AURORA_PAIR_TTL_SECS`, `AURORA_OPEN_ACCESS`, `AURORA_TRUST_LOCAL`, `AURORA_AUTO_*`.
Le preferenze di visualizzazione (colori, filtri, lingua, bande, macro) stanno nel browser; frequenze, programmazione, regole dell'automazione, durata del codice e radio (`radio.json`: modello, porta, profili) stanno in `data/`.

## Struttura

```
core/crates/   aurora-core (tipi, bus)  udp-bridge  udp-hub  engine-jtdx  engine-sim
               dxcc (cty.dat)  audio-spectrum  logbook  qso-engine (automazioni)  qso-export
               rig-control (CAT: Hamlib e OmniRig, frequenze, programmazione)  auth  remote-api (HTTP/WebSocket)  aurora (binario)
app/src/       pages  components  settings (una pagina per voce dell'albero)  lib  i18n (6 lingue)  render (cascata)  state  api
scripts/       avvia-sviluppo.ps1  associa-telefono.ps1
docs/          specifica, piani, rapporti, API, mancante.md
```

## Documentazione

- Specifica: `docs/2026-10-24-aurora-design.md` · API: `docs/api.md` · Flussi UDP: `docs/udp-flussi.md`
- Piani: `docs/2026-10-24-aurora-piano*.md` · Rapporti: `docs/fase0-rapporto.md`, `docs/piano2-rapporto.md`, `docs/piano3-rapporto.md`, `docs/piano4-rapporto.md`
- Cosa manca: `docs/mancante.md` · Memoria di progetto: `memory.md` · Cronologia: `CHANGELOG.md`

## Sviluppo

```
cd core && cargo test --workspace      # 1686 test del core
cd app && npm install && npm test      # 839 test dell'interfaccia
cd app && npm run build                # build di produzione (tsc + vite)
cd core && cargo clippy --workspace --all-targets
```

Sul PC con Aurora accesa, i test del core si lanciano con `--target-dir target/testrun` (altrimenti Windows blocca `aurora.exe`).

## Sostieni Aurora

Aurora è gratuita e lo resta. Se ti è utile e vuoi aiutarne lo sviluppo, puoi fare una donazione con PayPal:

[![Dona con PayPal](https://img.shields.io/badge/Dona_con-PayPal-00457C?style=for-the-badge&logo=paypal&logoColor=white)](https://www.paypal.com/donate/?hosted_button_id=MY55Q6GDQEH8L)

Grazie di cuore a chi ha già donato: il vostro sostegno conta. I sostenitori che lo desiderano sono ringraziati in [SOSTENITORI.md](SOSTENITORI.md).

## Licenza

Aurora e' software libero, rilasciato con la **GNU General Public License versione 3** (`GPL-3.0-only`: il motore proprio contiene algoritmi di JTDX e WSJT-X, rilasciati con la GPL 3): testo completo in [`LICENSE`](LICENSE). Copyright (C) 2026 Tiziano Cassone (IU3WJQ). Le librerie di terzi e i loro avvisi sono in [`THIRD-PARTY-NOTICES.md`](THIRD-PARTY-NOTICES.md) e [`docs/licenze-terze-parti.md`](docs/licenze-terze-parti.md).

Se usi il codice o le tabelle di Aurora in un tuo progetto, ti chiedo per cortesia di farmelo sapere aprendo una segnalazione su GitHub e di citare l'autore, Tiziano Cassone IU3WJQ.

Chi ridistribuisce Aurora, anche modificata, deve farlo con la stessa licenza e rendere disponibili i sorgenti. Le librerie di terzi che l'interfaccia include (`leaflet` per la mappa, licenza BSD-2-Clause, `world-atlas` e `topojson-client`, licenza ISC;  le tessere dello sfondo della mappa sono di Esri e National Geographic, con la loro attribuzione sulla mappa, e le altre dipendenze elencate in `app/package.json` e `core/Cargo.toml`) mantengono le proprie licenze.

Mappe della Terra: NASA Earth Observatory (Blue Marble Next Generation, Black Marble), immagini della NASA ad uso libero con citazione della fonte; carta politica disegnata da Aurora con i dati di Natural Earth (dominio pubblico). Vedi [`docs/mappe.md`](docs/mappe.md).

**Marchi.** Aurora è un progetto di software libero indipendente di Tiziano Cassone IU3WJQ. Non è affiliata, approvata né collegata a FlexRadio Systems. FlexRadio™, SmartSDR™ e AURORA™ (il nome della serie di ricetrasmettitori di FlexRadio) sono marchi dei rispettivi proprietari e sono citati solo per identificare i loro prodotti.
