# Changelog

## 1.6.16 - 2026-12-13

### Aggiunto

- SDR RTL-SDR (beta): Aurora riceve con una chiavetta RTL-SDR (V3, V4 e simili) collegata via USB, senza radio ne' scheda audio ne' programmi esterni. La chiavetta diventa un ingresso audio «RTL-SDR (nome)», segue frequenza e modo scelti in Aurora e alimenta waterfall e decodificatori (FT8 e gli altri modi, fonia in USB/LSB/AM/FM). Per trasmettere serve sempre la radio. E' una funzione IN PROVA e SPENTA DI FABBRICA: da spenta Aurora non cerca chiavette, non avvia nessun thread e non usa CPU. Si accende in Impostazioni › SDR (beta) › Attivazione › «Abilita SDR (beta)». La voce ha otto pagine (Attivazione, Dispositivo, Ricezione, Modi e filtri, Audio e registrazione, Radio e sintonia, Diagnostica, Aiuto), ognuna con «Ripristina valori di base»: avvio della ricezione all'apertura (o con Avvia/Ferma), nome per ogni chiavetta, «Aggiorna elenco», frequenza di campionamento da 0,96 a 2,88 Msps, campionamento diretto automatico/I/Q/spento, guadagno automatico o manuale con avviso di SOVRACCARICO (anche accanto al livello sotto il waterfall), tempi dell'AGC, CW a banda stretta con nota regolabile, squelch per la fonia, FM con de-enfasi 50/75 µs e FM larga broadcast, ascolto in cuffia mentre decodifica (mai sull'uscita di trasmissione, muto in TX), diagnostica con CPU del ricevitore, campioni persi ed errori recenti, prova della chiavetta. Solo dal PC. Cerchiamo chi la prova: se qualcosa non va, premere «Invia rapporto SDR» (in Attivazione o Diagnostica: manda il pacchetto di assistenza con la sezione SDR, senza dati personali) e aprire una segnalazione su GitHub (https://github.com/wifi75/Aurora/issues) con il codice ricevuto, il modello della chiavetta, il sistema e cosa e' successo. Secondo giro, tutto SPENTO di fabbrica e solo dal PC: server rtl_tcp in rete (chiavetta su un altro computer, riconnessione automatica), fino a 4 chiavette insieme (una per banda, per numero di serie), pulizia del segnale (soppressore di disturbi NB, riduzione del fruscio NR, notch manuale o automatico), registrazione di IQ (cu8/cf32 con file .json) e audio (WAV) con riascolto e cancellazione, taratura guidata in ppm con una frequenza nota, «Ricevo con l'SDR, trasmetto con la radio» (con silenzio in trasmissione; attenzione: la chiavetta sulla stessa antenna o vicina si rompe in trasmissione, serve un relè o una protezione), memorie e scansione (solo la frequenza dell'SDR, mai la radio). Il «Rapporto SDR» non contiene cartelle, indirizzi rtl_tcp ne' nomi delle memorie. Provata solo con chiavette finte e un server rtl_tcp finto nelle prove automatiche; mai con chiavette vere, rete vera o radio vera.
- SSTV: nuovo modo MP73 (famiglia MP di MMSSTV, usato in FM su 2 m, 145.500 MHz; richiesta di Les, #189), in ricezione e trasmissione: 320x256 a colori, righe a coppie come i PD (sincronismo 9 ms, 140 ms per canale), circa 73 s, con il VIS esteso a 16 bit di MMSSTV.

### Corretto

- Display della radio con Cat4OM (#196, Roberto): negli stili con il secondo VFO (FT-2000 e simili) il VFO B restava vuoto perche' con Cat4OM non veniva letto. Ora frequenza e modo del VFO B arrivano dallo stato che Cat4OM pubblica per ogni VFO (quello di nome «B»). Con prova automatica; non provato con una radio vera.
- WSPR: nelle righe «NOMINATIVO LOCATORE POTENZA» (es. «N8VIM FN42 37») il locatore veniva preso per il nominativo di chi trasmette: il paese risultava sbagliato (FN42 dava Francia invece di Stati Uniti) e anche il confronto con la lista dei desiderati. Ora chi trasmette e' il primo nominativo, il locatore resta il locatore (segnalato da F5DQK, pagina 12 del suo PDF). Con prova automatica.
- Telefono: Aurora chiedeva spesso una nuova associazione anche con lo stesso indirizzo del PC, perche' il browser del telefono a volte perde il cookie. Ora dopo l'associazione il telefono tiene anche una copia della chiave e, se il cookie manca, il PC lo rimette da solo (finche' il dispositivo non viene tolto da «Dispositivi associati»). Vale per le associazioni fatte da questa versione in poi. Non provato con un telefono vero.
- Menu in alto: la voce scelta (FT8 · FT4 · WSPR, VHF, Digimodi...) ha ora lo sfondo pieno e ben colorato, in tema scuro e chiaro, con il pallino bianco; prima il colore era troppo debole e non si capiva quale fosse. Corretto sulle regole CSS, non visto a schermo.
- Elenchi di decodifica (Attivita' di banda, Finestra RX): nelle righe con lo sfondo chiesto da un programma collegato (Highlight Callsign) il nome del paese, l'ora, DT e frequenza restavano chiari e non si leggevano sul fondo chiaro; ora prendono il colore a contrasto come il resto della riga. Corretto sulle regole CSS, non visto in un'installazione vera.
- Correzioni di bug minori e piccoli miglioramenti.

## 1.6.15 - 2026-12-12

### Aggiunto

- Impostazioni › Aspetto › Lista e unità: nuova casella «Righe compatte» (richiesta di Marcel F5DQK, confronto con MSHV), spenta di fabbrica. Accesa, le righe di Attività di banda, CQ, Finestra RX e RX del Log sono più basse e senza le linee orizzontali di separazione, così nello stesso spazio entrano più messaggi; colori e evidenziazioni restano quelli del tema chiaro o scuro, sul telefono non cambia nulla.

### Cambiato

- Guida: corretti errori trovati da una revisione (privacy completa con statistiche e DX Cluster, Lvl TX come livello audio e non potenza, Accendi/Spegni disponibili anche con Cat4OM, macro premuta durante la trasmissione messa in coda, <TUNE>, <BOOKMARK> e <MACROS> disponibili, limiti del divisore 25-80%), tolti riferimenti a issue e date.
- Guida: pagine nuove per chi comincia (il primo collegamento in FT8, la prima foto SSTV, cosa serve per collegare la radio, il glossario delle sigle, vedere e sentire meglio).
- Macro: il testo del comando <TUNE> dice come funziona davvero (da solo accorda finché un secondo <TUNE> o <ESCAPE> lo ferma, al massimo 60 s).
- Documenti allineati.

### Corretto

- Correzioni di bug minori e piccoli miglioramenti.

## 1.6.14 - 2026-12-12

### Aggiunto

- Guida: nuova pagina breve «Il mio primo QSO in CW» (10 passi, per chi non ha il tasto telegrafico e preferisce leggere il Morse decodificato): pagina dei modi testuali, menu Modo, pulsante CQ (F2) che trasmette da solo, finestra Ricezione, Call, Info, Bye, testo proprio con RX/TX ed Esc per fermare; in otto lingue

### Modificato

- Guida, barra delle macro, comandi delle macro, «Modificare una macro», finestre di ricezione e trasmissione e CW: pagine riordinate e rese più semplici per chi comincia (prima «cosa premo e cosa succede», poi i dettagli sotto la nota «Per chi vuole di più»; sigle spiegate la prima volta: WPM, baud, AFC, squelch, S/N). Corretto un errore: in CW, PSK e RTTY F10 non è «RX» ma una velocità (CW 15, 20, 25 WPM su F10, F11, F12), e si torna in ascolto con RX/TX, Pausa o Esc. Nessun comportamento cambiato; sei lingue più olandese e russo

### Corretto

- Attività di banda con «Messaggi del QSO solo nella Finestra RX» acceso (#193): la stazione del QSO in corso non sparisce più del tutto, resta il suo messaggio più recente non rivolto a noi (di solito il suo CQ), anche subito dopo la fine del QSO; i messaggi a noi restano solo nella Finestra RX
- FT8, doppio clic su una riga DXpedition `A RR73; B <DX> -12` (#193): ora si chiama la stazione che la trasmette (il nominativo tra `< >`), come WSJT-X. Prima la riga non era leggibile come risposta: il DX non cambiava, Abilita Tx si accendeva e Aurora tornava a chiamare la stazione di prima. Se il rapporto della riga è per noi si riparte da lì (R+rapporto)
- Log: la colonna Paese non è più vuota quando il QSO è stato registrato senza paese (es. 9M2EZR): il nome si calcola dal nominativo con cty.dat, e i nuovi QSO si salvano con il paese di cty.dat quando la ricerca QRZ.com/HamQTH non lo dà
- Correzioni di bug minori e piccoli miglioramenti.

## 1.6.13 - 2026-12-12

### Aggiunto

- SSTV: 17 foto di esempio nuove nella cartella delle foto da trasmettere (spazio e ISS, aurora boreale, antenne e tralicci, tasto Morse, montagna, mare, inverno e Natale), tutte di dominio pubblico o CC0, con i crediti in `demo-sstv/CREDITI.txt`. Chi installa Aurora trova più scelta senza dover cercare le foto.
- SSTV, pannello Trasmetti: il pulsante «Nuova / Pulisci tutto» (con suggerimento) chiede conferma accanto a sé e riparte da una composizione vuota, togliendo foto di sfondo, livelli di testo e forme, foto ricevuta e ritocchi; modelli salvati, modo e impostazioni restano, e «Annulla» la riporta indietro. È spento se la composizione è già vuota o durante la trasmissione.

### Modificato

- SSTV, visore delle foto: scheda di larghezza fissa (fino a 860 px, mai oltre lo schermo) e centrata, foto ingrandita in un riquadro di altezza fissa col suo rapporto; riga dei dati su una sola linea e pulsanti raggruppati (Cancella e Chiudi a destra, separati) che non escono dalla scheda e non si spostano più passando da una foto all'altra, anche su telefono.
- SSTV, visore delle foto: la conferma di «Cancella» compare accanto al pulsante invece che in alto, così il mouse resta lì; le altre conferme del programma restano dove erano.
- Attività di banda: la stazione che si sta chiamando non sparisce più dall'elenco finché non risponde; resta visibile il suo messaggio più recente (CQ o risposta a un altro) con direzione, distanza, paese ed etichette, evidenziato come DX (#193).

### Corretto

- SSTV, ricezione: il nominativo che la stazione manda in FSK alla fine dell'immagine (FSK ID) non si perde più quando l'immagine finisce prima del previsto, viene presa senza VIS o è in un modo lento (Martin, Scottie, PD): prima l'ID arrivava mentre Aurora aspettava ancora le ultime righe e veniva scartato; ora si tiene e si assegna alla foto appena si chiude.
- SSTV: tornando nella pagina SSTV da FT8 o da un altro modo la radio va sulla frequenza SSTV della banda in cui si trova (14,230 MHz sui 20 m, 7,165 sui 40 m, 21,340 sui 15 m...) secondo il piano IARU, come gli altri modi; prima andava sempre sui 20 m e il pulsante dei modi testuali spostava la radio anche sul piano PSK, accavallando i due comandi. Nelle bande senza frequenza SSTV (30, 17, 12 m) o in trasmissione la radio resta dov'è.
- Elenchi dei messaggi: quando un programma collegato (GridTracker, JTAlert) chiede lo sfondo di una riga senza il colore del testo, o con un testo che non si legge su quello sfondo, il testo diventa nero o bianco a contrasto. Prima, sul tema scuro, le righe con sfondo chiaro (beige) avevano il testo chiaro e non si leggevano.
- FT8 (#193): fuori da un'attivita' speciale (contest con messaggi propri, Fox, Hound) i messaggi standard, /P e RTTY Roundup che contengono «/R» (o cominciano con «TU; ») si scartano, come fa il decodificatore classico di WSJT-X 3.3 (`lib/ft8/ft8b.f90:467-470`, `ncontest = 0`): i nominativi /R si usano solo nei contest VHF. Dentro un contest passano. Prove automatiche: falso con /R scartato fuori contest, accettato con EU VHF, messaggi senza /R invariati.
- Correzioni di bug minori e piccoli miglioramenti.

## 1.6.12 - 2026-12-11

### Corretto

- FT8 (#193): false decodifiche come «CQ CQ6UXX/R FE06» (nominativo con /R e locatore di un altro continente) ora si scartano. Aggiunto il controllo di WSJT-X 3.3.0-beta6 (`ft8bvar.f90`) che passa nominativo e locatore dei CQ con /R nella tabella dei paesi; prima i nominativi con barra non si giudicavano. Prova automatica: il falso si scarta, un nominativo vero con /R e il suo locatore passano.
- SSTV, Trasmetti (#189, Linux): tornando da Ricevi l'anteprima restava vuota (solo la scacchiera) pur con i livelli nell'elenco. Il compositore ora ridisegna l'immagine e le maniglie quando la scheda torna visibile e quando il browser restituisce il contesto del canvas. Provato con prova automatica e sul codice, non su Linux vero.
- Correzioni di bug minori e piccoli miglioramenti.

### Aggiunto

- Scostamento di frequenza per i transverter (richiesta di F5DQK): in Impostazioni › Stazione › Radio, riquadro «Transverter», spento di fabbrica. Per ogni banda (per esempio 3 cm) si sceglie la banda della radio usata come IF (per esempio 2 m), l'oscillatore locale in kHz e il segno (LO + IF, oppure LO − IF per i transverter con inversione), con l'anteprima «144,100 MHz (IF) ↔ 10 368,100 MHz». La radio resta in IF; display, bande, log, ADIF, spot e rapporti usano la frequenza vera. Si converte solo quando l'operatore sceglie una banda o una frequenza o la radio cambia; alla riconnessione si legge e basta. Frequenze non convertibili rifiutate con un errore chiaro. Con un transverter in uso la correzione Doppler dei satelliti non funziona. Provato con prove automatiche, non con un transverter vero.
- NAVTEX in sola ricezione (#191): nuovo modo «NAVTEX» nella pagina dei modi testuali, con il ricevitore SITOR-B di Amtor FEC (100 baud, 170 Hz, mark e space scambiati da soli in LSB). Riconosce i messaggi «ZCZC B1B2nn … NNNN» e li mostra al posto della finestra di trasmissione: ora UTC, stazione, tipo (avvisi di navigazione, meteo, soccorso...), numero e testo, con i messaggi interrotti segnati come incompleti. Filtro per stazione e tipo, ma avvisi di navigazione (A), meteo (B), soccorso (D) e messaggi 00 restano sempre visibili; elenco salvato (ultimi 300) e salvataggio in .txt. Le frequenze 518, 490 e 4209,5 kHz sono solo indicate: Aurora non cambia frequenza ne' modo alla radio, e in NAVTEX non trasmette. Guida e testi in otto lingue. Da provare in onda: provato solo con segnali generati.

## 1.6.11 - 2026-12-11

### Corretto

- Cascata nera o ferma sui PC con pochi processori (#186): cascata piu' leggera in automatico. Quando e' accesa la modalita' «PC lento» o la coda dell'audio verso la cascata supera la meta', l'audio si filtra e si decima vicino ai 12 kHz prima della trasformata (a 48 kHz FFT da 16384 punti invece di 65536) con gli stessi canali da 0,732 Hz, gli stessi livelli e l'anti-click; con la coda oltre meta' si calcola una riga su due (la saltata ripete la precedente), mentre decodifica e livello ricevono sempre ogni blocco. Accensione e spegnimento con isteresi e una riga nel registro. Sui PC normali la cascata resta identica (stessa impronta delle righe). Provata con prove automatiche e misure (circa da 2 a 2,7 volte meno lavoro per riga), non su un PC vecchio vero.
- Correzioni di bug minori e piccoli miglioramenti.

## 1.6.10 - 2026-12-11

### Corretto
- Guida allineata alle versioni 1.6.5-1.6.9 in otto lingue: SSTV, il pulsante «Dimensione reale» della scheda Trasmetti (gruppo del menu e anteprima ai pixel del modo, con scorrimento, scelta ricordata); Satelliti, «Correggi il Doppler sulla radio» agisce solo con la pagina Satelliti aperta e «Doppler in secondo piano» (prima non descritto) vale solo dopo averla aperta nella sessione; finestra Trasmissione, il segno «LoTW» del DX viene solo dall'elenco ARRL entro i mesi scelti (la Guida citava ancora la ricerca del nominativo).
- SSTV, scheda Trasmetti con la stessa disposizione di Ricevi (#189): l'anteprima occupa lo spazio come l'immagine in ricezione (prima piu' piccola per i 140 px sempre riservati allo spettro), sotto c'e' la stessa striscia di sintonia (spettro con i segnaposto 1200/1500/2300, «Correzione», cascata in digitale) e in fondo la riga di stato su una riga. Trasmettendo lo spettro del segnale che parte copre la striscia, alto uguale (niente salti). Anteprima e striscia si spostano e allargano come in Ricevi, con la stessa disposizione salvata e «Ripristina disposizione» anche nel menu di Trasmetti.

## 1.6.9 - 2026-12-10

### Aggiunto

- Pacchetto di assistenza: nuovo file `diagnostica/sequenza.json` con le impostazioni della Sequenza (arresti del Tx, «Con l'interruttore Split acceso non fermare il Tx», contatori, messa a log), l'interruttore Split e lo split della radio, per capire perche' il Tx si e' fermato (#182). Niente nominativo, locatore o chiavi.
- SSTV, scheda Trasmetti: pulsante «Dimensione reale» come in ricezione; l'anteprima si vede ai pixel veri del modo (per esempio 320×256), con scorrimento dentro il riquadro se non entra; premuto di nuovo torna ad adattarsi al riquadro. La scelta si ricorda. Anche il pulsante «Dimensione reale» della ricezione ora si vede acceso nel menu (#189).

### Corretto

- Satelliti, «Correggi il Doppler sulla radio»: con la pagina dei satelliti chiusa (e «Doppler in secondo piano» spento) la radio non viene piu' spostata sulla frequenza del satellite a ogni passaggio. Gli avvisi dei passaggi leggevano lo stato ogni 30 s e tenevano la pagina «aperta», cosi' lavorando in HF la frequenza saltava tra la banda e il satellite; ora conta solo la pagina aperta davanti all'operatore (#190).
- «Sulle frequenze FM scrivi FM dati»: sulla chiamata SSTV 144.500 MHz (±5 kHz) cambia solo USB dati, che diventa FM dati; USB, LSB e gli altri modi restano come scelti. Il 432.500 MHz non conta piu' come FM. I tratti FM del piano di banda restano come prima (#188).
- Correzioni di bug minori e piccoli miglioramenti.

## 1.6.8 - 2026-12-10

### Corretto
- SSTV, scheda Trasmetti: «+ Foto ricevuta» mette sempre l'ultima foto arrivata, non piu' quella gia' portata nel compositore in precedenza (#189).
- SSTV, scheda Trasmetti: anteprima della composizione piu' grande su schermo largo; lo spazio riservato sotto (spettro della trasmissione e riga di stato) e' quello misurato e la nota lunga della riga di stato sta su una riga, intera nel suggerimento (#189).
- Correzioni di bug minori e piccoli miglioramenti.

## 1.6.7 - 2026-12-10

### Corretto
- Messaggi rivolti a noi con nominativi non standard o composti: «<EA8/IU3ABC> K1ABC -10» o «<IU3ABC> TX5/BB2BB RR73» ora sono riconosciuti come diretti a noi (evidenza, riga ferma del QSO, suoni), confrontando il nominativo di base come il motore; un `<...>` non risolto non conta mai.
- Attivita' di banda e telefono: durante un QSO tornano a mostrare una sola riga della stazione chiamata, come nella 1.6.5; la correzione #173 (restano anche i suoi messaggi diretti ad altri) vale solo per la Finestra RX.
- Finestra Trasmissione, «Collegato/✔» del DX: si aggiorna appena il QSO va a log (o ne arriva uno da un altro log) e il log non si riscarica piu' a ogni cambio di DX.
- Finestra Trasmissione, segno «LoTW» del DX: non dipende piu' da «Segna chi usa LoTW» di Attivita' di banda (conta solo il limite dei mesi) e non sparisce a meta' QSO quando il DX esce dagli ultimi messaggi.
- Finestra Trasmissione, conferme del DX: conta anche la cartolina QSL ricevuta («✔ QSL») e non piu' Club Log, che in Aurora e' solo invio e non porta conferme; suggerimento e Guida aggiornati in otto lingue.
- Guida e suggerimenti dello Split (FT8/FT4): con «Tx/Rx Split» acceso la regola «Ferma il Tx se il DX risponde a un altro» si salta solo con la radio davvero in split via CAT o con l'opzione «...anche senza split sulla radio» accesa (prima la Guida diceva che non valeva mai); percorso corretto Impostazioni › Stazione › Radio (CAT e PTT); etichetta della stessa opzione nella tabella delle impostazioni del motore (mostrava la chiave grezza).
- Novita' 1.6.5 in portoghese: «Contactado» al posto di «Trabalhado», come nell'interfaccia.
- Programma Windows: agente, browser, Esplora risorse e copia di aiuto dell'aggiornamento partono senza ereditare l'errore standard di Aurora (non possono piu' scrivere in `crash/stderr.log` e far nascere un pacchetto «crash» falso); un `taskkill` non riuscito lascia una riga nel registro invece di essere ignorato.
- Correzioni di bug minori e piccoli miglioramenti.

## 1.6.6 - 2026-12-10

### Corretto
- Finestra Trasmissione, segno «LoTW» del DX: compare solo se il DX e' nell'elenco ARRL degli utenti LoTW con l'ultimo invio entro i mesi scelti, come in Attivita' di banda. Prima lo prendeva anche dalla stazione LoTW che chiamava il DX e dal «accetta LoTW» dichiarato su QRZ.com (#187).
- Finestra RX: le righe della stazione chiamata dirette ad altri non spariscono piu' alla trasmissione successiva (la nostra riga Tx diventava la riga ferma del QSO e nascondeva i suoi messaggi non rivolti a noi) (#173).
- «Sulle frequenze FM scrivi FM dati»: le frequenze di chiamata SSTV 144.500 e 432.500 MHz (menu della pagina SSTV) contano ora come FM, quindi la radio passa in FM dati invece di restare in USB dati. Con l'opzione spenta nulla cambia (#188).
- Correzioni di bug minori e piccoli miglioramenti.

## 1.6.5 - 2026-12-10

### Aggiunto
- **Pile-up con il solo interruttore Split (#182)**: nuova opzione, spenta di fabbrica, «Con l'interruttore Tx/Rx Split acceso non fermare il Tx quando il DX risponde a un altro (anche senza split sulla radio)» (Impostazioni › Modi › FT8 · FT4 › Sequenza, riquadro «Chiamata e arresto»). Accesa, con «Tx/Rx Split» acceso la chiamata continua anche se la radio non e' in split via CAT; spenta resta il comportamento di prima (serve anche lo split della radio). Chiave `SplitSwitchKeepsCalling` (`remote-api/src/engine_settings.rs`), `SequenceSettings::split_switch_only` in `engine-native/src/tx.rs`, prova `split_switch_only_keeps_calling_without_radio_split`; testi e Guida in otto lingue.
- **LoTW e conferme del DX nella finestra Trasmissione (#187)**: nuova opzione, spenta di fabbrica, «Nella finestra Trasmissione mostra se il DX usa LoTW e lo stato delle conferme» (Impostazioni, riquadro «Comandi e avvio», accanto ai pulsanti Tune e Log QSO). Accesa, sulla riga di bandiera e paese del DX scelto compare «LoTW» se la stazione lo usa (elenco dell'ARRL arrivato con i messaggi o ricerca del nominativo gia' fatta) e, se il log interno ha gia' un QSO con lei su questa banda e questo modo, «Collegato» oppure «✔» con i servizi che l'hanno confermato (LoTW, eQSL, Club Log, QRZ). Solo dati gia' sul PC, nessuna ricerca in piu'; resta visibile per tutto il QSO anche quando Attivita' di banda scorre veloce. Guida, sei lingue, olandese e russo.

### Migliorato
- **Interfaccia piu' leggera a lungo andare**: la cascata dei modi digitali riusa lo stesso buffer per ogni riga invece di crearne uno nuovo (meno lavoro per il garbage collector con la cascata accesa per ore); gli orologi del livello d'ingresso, dell'ora UTC della barra di stato e della sequenza Luna non ridisegnano piu' nulla con la finestra nascosta o ridotta a icona e si aggiornano subito al ritorno. Nessun cambio visibile, nessun dato perso.
- **Meno memoria con la cascata aperta**: il motore tiene in memoria al massimo 34 secondi di righe della cascata invece di oltre 4 minuti (circa 25 MB in meno, sempre occupati dopo pochi minuti a interfaccia aperta); lo S-meter calcola il pavimento del rumore senza creare e ordinare una lista nuova circa 7 volte al secondo. Nessun cambio visibile.

### Corretto
- **Falsi pacchetti «crash» dopo un aggiornamento**: quando Aurora chiudeva un Aurora vecchio rimasto acceso (o l'agente prima di un aggiornamento), `taskkill` scriveva i suoi errori («processo non in esecuzione») sull'errore standard, che e' rediretto in `crash/stderr.log`; al riavvio il file pieno faceva passare l'esecuzione precedente per un arresto improvviso e mandava un pacchetto «crash» finto. Ora uscita ed errori di `taskkill`/`kill` vengono scartati (come gia' per `reg`). Visto nel pacchetto D010F3E9 (1.6.3): nessun arresto vero, log pulito.

## 1.6.4 - 2026-12-09

- Con «Split: Radio», se la radio non accetta lo split (VFO di trasmissione non spostato o split non acceso) Aurora non trasmette in quel periodo invece di emettere sulla frequenza sbagliata: errore nel registro e avviso a schermo «Trasmissione annullata»; il periodo dopo si riprova normalmente. Nulla cambia con «Simulato», «Nessuno» o senza CAT.

## 1.6.3 - 2026-12-09

- Sintonia dal display della frequenza in alto a destra (#173): un clic sulle cifre apre una casella per scrivere la frequenza (MHz o kHz, con punto o virgola; fino a 1500 si legge come MHz, `136k` per i kHz bassi), Invio la manda alla radio, Esc annulla; un valore fuori da 0,1-1500 MHz o scritto male resta nella casella con un messaggio chiaro. Nuova opzione, spenta di fabbrica: «Rotellina sul display della frequenza» (Impostazioni › Stazione › Radio, sotto lo stile del display): la rotellina del mouse sulla cifra sotto il puntatore (MHz, 100/10/1 kHz, 100/10 Hz) sale o scende di un passo; gli scatti si sommano e la radio riceve una sola frequenza dopo 0,3 s. Solo sul PC, con la radio che risponde e non in trasmissione; fuori dalle bande radioamatoriali il core non sposta la radio e lo dice.
- Nuova opzione, spenta di fabbrica: «Passando a un modo digitale, metti la radio in USB dati» (Impostazioni › Stazione › Radio, sotto l'FM dati). Accesa, con «Modo per FT8/FT4 e gli altri modi digitali» su «Non toccare», quando Aurora passa a FT8, FT4, JT65, JT9, JT4, Q65, MSK144, FST4, FST4W o WSPR e la radio e' in un altro modo (per esempio rimasta in CW) la radio va in USB dati (PKTUSB/USB-D/DATA-U; USB se non ha il modo dati), come JTDX, WSJT-X e MSHV. Solo al cambio di modo, mai all'avvio, alla chiusura, al cambio di banda o in trasmissione; nessun comando se la radio e' gia' in USB dati; CW, RTTY, SSTV, DRM e WEFAX non si toccano. Con Hamlib e TCI (#173).

## 1.6.2 - 2026-12-09

- Split della radio (Fake It, Radio) e tono di trasmissione sempre d'accordo: passando il PTT da CAT a RTS/DTR/VOX senza riavviare, o con lo Split DX di uno spot acceso, il tono non resta spostato mentre la radio non si sposta; con «Fake It» (Hamlib e OmniRig), se la radio non accetta il cambio di frequenza la trasmissione non parte e si vede «spostamento della radio non riuscito», invece di uscire nel posto sbagliato.
- Nuova opzione di WSJT-X 3.3.0 beta 13, spenta di fabbrica: «MSK144/Q65: Tx fino al 73 ricevuto» con il tempo massimo in minuti accanto (1-60, di fabbrica 30), in Impostazioni › Modi › VHF · EME, riquadro «Trasmissione MSK144 · Q65». Accesa, in MSK144 e Q65 dopo il proprio RR73 lo si ripete periodo dopo periodo finche' arriva il 73 della stazione in QSO; il tempo massimo (contato dal primo RR73), lo Stop, un QSO diverso e il controllo della trasmissione (watchdog) la fermano comunque. Durante la ripetizione il contatore «RR73/73» non conta; con RRR o «Sh» non vale e il 73 (Tx5) non si ripete.
- Nuova opzione, spenta di fabbrica: «Se manca il locatore, stima direzione e distanza dal centro del paese» (Impostazioni › Aspetto, gruppo delle liste, accanto all'azimut). Per le stazioni senza locatore (CQ senza griglia o sentite solo a meta' QSO) km e gradi si stimano dal centro del paese del nominativo e si vedono in corsivo con «~» davanti, con il suggerimento «stima dal centro del paese»; appena la stazione manda il locatore si usa quello (richiesta #184).
- Lorenzo nel programma Windows: togliere e rimettere la spunta (o chiudere e riaprire la finestra) e' immediato: dopo la prima apertura la finestra si nasconde invece di chiudersi e si rimostra davanti senza ricaricarsi; all'uscita del programma si chiude davvero.
- TCI: con lo split vero la trasmissione parte solo se lo split sulla frequenza di trasmissione risulta confermato (se no lo si richiede, e senza conferma il PTT non parte con un errore chiaro); una richiesta di split interrotta dallo spegnimento della SDR si rifa' alla prima trasmissione dopo l'accensione (come WSJT-X 3.3.0 beta 13).
- Lorenzo: il pannello laterale (Avvisi) e' quasi opaco (95%, senza sfocatura): la mappa vista sfocata attraverso il vetro sembrava una striscia strana.
- Scheda del nominativo (Attivita' di banda e Cluster): con molto traffico non si chiude piu' a ogni riga nuova; lo scorrimento automatico dell'elenco la chiude solo se il nominativo non e' piu' sotto il mouse (#184).
- Wait and Call (come WSJT-X 3.3.0 beta 13): se la chiamata scattata si ferma perche' il DX risponde a un altro vicino alla nostra frequenza, il pulsante resta armato con le chiamate non usate (tre per armamento) e il DX si richiama alla prossima apertura; uno STOP dell'operatore ora disarma Wait and Call.
- Doppio clic su una firma di chiusura «DE <nominativo> 73» di un'altra stazione: parte la chiamata a quel nominativo (Tx1, o Tx2 con «Salta Tx1»), come WSJT-X 3.3.0 beta 13; prima non succedeva niente.
- QRZ con direzione («QRZ DX K1ABC», «QRZ NA K1ABC»): vale come il CQ con direzione anche per Wait and Call e Wait and Pounce e per la regola delle Automazioni che rispetta la direzione del CQ (come WSJT-X 3.3.0 beta 13).
- Attivita' di banda non si svuota piu' a ogni trasmissione con lo split («Fake It» o «Rig»): lo spostamento della radio durante il Tx non conta piu' come cambio di frequenza (#185).
- Attivita' di banda, tasto Filtro: due pillole «Paese lavorato ma non confermato = DXCC nuovo» e «Griglia lavorata ma non confermata = griglia nuova» (spente di fabbrica, le stesse di Impostazioni > Notifiche), ricordate anche nei preset del filtro (#183).
- Lorenzo: spegnendo la spunta nelle Impostazioni la finestra (e la finestrella degli avvisi) si chiude da sola; prima restava aperta.
- Finestra RX: le righe gia' entrate restano anche quando la frequenza Rx si sposta (per esempio chiamando il DX), come «Rx Frequency» di WSJT-X e JTDX; prima la lista si ricalcolava sulla frequenza Rx del momento e le righe del DX con altre stazioni sparivano (#173).

## 1.6.1 - 2026-12-09

- **Lorenzo, finestra spostabile, barra in ordine, radar e plancia nell'area libera, fascio che gira**: la finestra (senza cornice) si sposta dalla maniglia ⠿ e da ogni scritta della barra (prima solo dai pochi pixel vuoti); radar e plancia non finiscono piu' sotto la barra, sopra la barra di stato o sotto la colonna delle stazioni e si adattano alla misura della finestra; la barra ha titolo e «Ham Radio Alert» su due righe, e nelle finestre strette la seconda riga parte da sinistra; i riquadri «Riepilogo avvisi» e «Tipi di avviso» sono pieni, restano dentro la finestra e non si sovrappongono al testo sotto; le animazioni (fascio del radar, aureole) dipendono dall'opzione «Animazioni» di Lorenzo e non piu' dal «riduci movimento» del sistema, che spesso e' attivo senza saperlo (desktop remoto, VPN) e le fermava del tutto.
- **Lorenzo, si apre appena lo accendi e la mappa si rimpicciolisce**: mettendo la spunta in Impostazioni > Aspetto e avvisi > Lorenzo la finestra si apre subito (senza passare dal menu Pagine, che resta per riaprirla). Nella vista Terra la rotellina ora zooma anche indietro, fino a vedere il mondo piu' piccolo del riquadro (fondo scuro sopra e sotto), oltre che avanti.
- **Cascata anche senza scheda grafica (#182, EA3CUU)**: se WebGPU e WebGL2 non partono, o il driver perde il contesto grafico di continuo (schede vecchie, processo grafico bloccato da Windows), la cascata non sparisce piu' con «Questo browser non supporta la grafica accelerata»: passa a un disegno senza scheda grafica (Canvas 2D) con lo stesso aspetto, segnalato da una piccola nota «Cascata in modalita' compatibile», e ogni minuto riprova la scheda grafica. L'avviso resta solo se non parte nemmeno questo.

## 1.6.0 - 2026-12-09

- **Cascata, non resta piu' spenta (#182, EA3CUU, FT8)**: se il contesto grafico veniva perso troppe volte la cascata mostrava «Questo browser non supporta la grafica accelerata» e non tornava piu' fino al riavvio di Aurora. Ora riprova da sola ogni 15 secondi, e il controllo iniziale della grafica rilascia il contesto di prova (ogni tentativo ne lasciava uno vivo, e al limite del browser i piu' vecchi, cascata compresa, venivano persi).
- **Lorenzo, nuova disposizione, suoni per tipo e silenzio dei suoni doppi**: la vista riempie tutta la finestra con barra sottile traslucida in alto (menu «Riepilogo avvisi» e «Tipi di avviso»), colonna delle stazioni traslucida a destra o a sinistra («Lato dei pannelli»), barra di stato in basso, tasto H per nascondere i pannelli e scheda in finestrella accanto alla tessera; schede compatte di fabbrica e «Dimensione dell'interfaccia» piccola/media/grande; sulla Terra zoom con rotellina, trascinamento, «Adatta», notte scura con luci delle città, Sole, Luna e griglia ogni 30°; nella tabella delle regole la colonna «Suono» per tipo di avviso con prova ▶ e la categoria di suoni «Messaggistica» (13 suoni); «Con Lorenzo aperto, zittisci i suoni di Aurora» (acceso di fabbrica: tacciono i suoni per le novità che Lorenzo già copre, battito ogni 5 s, dopo 15 s senza battito Aurora torna a suonare); presentazione in cima alle Impostazioni di Lorenzo con «Apri Lorenzo» e il collegamento alla Guida.
- **Tx6: i tre tastini del CQ sono modificabili**: etichetta (la scritta sul tastino, fino a 8 caratteri) e testo nel CQ (POTA, DX, 000...) si cambiano con doppio clic o clic destro; il campo di testo in piu' accanto ai tastini non c'e' piu'; il tastino acceso si vede bene (pieno e colorato) e un secondo clic torna al CQ normale. Guida in tutte le lingue.
- **CAT, FM dati automatico sulle frequenze FM (#180, Les G0, FT-991)**: nuova casella «Sulle frequenze FM scrivi FM dati invece di USB dati» in Impostazioni > Stazione > Radio (CAT e PTT), spenta di fabbrica. Accesa, dove Aurora scrive gia' il modo (cambio di frequenza, collegamento, CW) sui tratti FM del piano di banda (10 m dal piano HF IARU R1; 6 m, 2 m, 70 cm dal Band Plan ARI; 145,500 compreso, 144,800 e le HF no) USB dati e LSB dati diventano FM dati (PKTFM, DATA-FM, FM-D) e USB/LSB diventano FM; con TCI, OmniRig e radio senza FM dati si scrive FM. Nessun cambiamento per chi non la accende.
- **Lorenzo, la finestra degli avvisi** (facoltativa, spenta di fabbrica: Impostazioni > Aspetto e avvisi > Lorenzo, poi «Pagine» > «Apri Lorenzo»): in una finestra a parte le stazioni da non perdere (nuovo DXCC, zona CQ/ITU, griglia, prefisso, POTA, SOTA, desiderate, mai collegate) in tre viste, Terra NASA con linea giorno/notte, impulsi e archi, radar del fascio (azimut e distanza) e plancia dei premi DXCC/WAZ/ITU con i contatori della sessione; elenco con filtri e ricerca, scheda della stazione con le ricerche online, «Chiama» eseguito dalla finestra principale come il doppio clic sui decode, aggiunta ai desiderati; regole per tipo per suono, voce, popup e telefono (ntfy), solo CQ, solo 73 e SNR minimo. Non trasmette mai da solo. Guida e Novita' in tutte le lingue.
- **Lorenzo, pareggio con JTAlert**: barra in basso con le stazioni attive per banda (decode dell'ultima ora e spot del cluster), SFI/A/K (servizio «Sole» acceso) e scarto DT fuori tolleranza, evidenziato anche sulle schede; «Riepilogo avvisi» della sessione con clic per filtrare; popup in una finestrella ridimensionabile che nel programma Windows resta davanti; tasti rapidi configurabili (Chiama, Ignora, Desiderati, Nascondi, Cambia vista); testi liberi pronti dalla scheda, messi solo nel campo del testo libero. La finestra di Lorenzo si sposta dalla sua barra e si chiude con ×.
- **Lorenzo, stati USA e province canadesi**: il programma ricava lo stato USA o la provincia canadese di chi trasmette dal campo STATE del log, da Alaska/Hawaii e dalla cifra del prefisso canadese (campi nuovi `state` e `state_novelty` nei decode, WAS e province in `GET /stats`); in Lorenzo avvisi «nuovo stato/provincia» anche per banda, anelli WAS e province VE nella plancia, stato nella scheda. Notifiche sul telefono anche con la finestra di Lorenzo chiusa (scelta «Telefono anche a finestra chiusa», spenta di fabbrica). Con tre o quattro pannelli la vista va in alto a tutta larghezza.
- **Lorenzo, fase 2**: desiderati #2 e #3 con il loro colore ed elenco degli ignorati (tasto destro nella finestra o Impostazioni); «Tipi di avviso» accesi/spenti e colorati dalla finestra; da uno a quattro pannelli (avvisi, tutti, locali, DX, da collegare); scheda della stazione con tabella lavorato/confermato per banda (nominativo, paese, stato USA se noto) dal log e storia di QSO e decode; avvisi «CQ diretto a me», «nuovo continente» e parole chiave; ore UTC per voce e suoni e «Fuori dalla stazione»; il nuovo DXCC respira piano (fermo con riduci movimento o animazioni spente).

- **Guida JTAlert aggiornata**: dice il limite noto (JTAlert parte solo se trova WSJT-X, JTDX o MSHV in esecuzione, Aurora per lui e' sconosciuta, non provato con JTAlert vero) e l'alternativa di mandare i QSO direttamente al log (per esempio Logger32) in ADIF su UDP; sei lingue piu' olandese e russo.

- **Messaggi dell'autore, il token si verifica**: il campo ora si chiama «Token dell'amministratore» e spiega da dove si prende; accanto c'e' il pulsante «Salva e verifica» e una riga che dice se il servizio accetta il token («salvato e corretto», «sbagliato: accesso negato» o «servizio non raggiungibile»); il controllo parte anche da solo a ogni modifica.

- **Linux, pacchetto per l'assistenza**: il Desktop si cerca anche con `XDG_DESKTOP_DIR` e `~/Desktop` (prima solo con le regole di Windows, e il pacchetto finiva nella cartella dati), e il pulsante «Mostra» apre la cartella con `xdg-open` (macOS: `open`) invece di fallire con «open failed» (#180).
- **SSTV digitale (HamDRM) a 1400x800 e 1366x768: tutto il contenuto resta nel riquadro, senza scorrere**: in Trasmetti la riga di stato sotto l'anteprima usciva dal riquadro (spazio riservato sotto l'immagine troppo scarso per spettro, cascata e riga di stato: `--sstv-below` 11,5 -> 15 rem), in Ricevi la riga TIME/FRAME FAC MSC finiva fuori vista (l'indicatore di sintonia del digitale e' piu' alto: nuovo `--sstv-below` 13,5 rem solo se c'e' `.sstv-dtune`), e il menu laterale, con le opzioni del digitale, scorreva di una quindicina di pixel tagliando «Impostazioni SSTV» (spazi del menu 12 -> 9 px, e su finestre basse 5/4 px). La nota lunga della riga di stato fa al massimo due righe (il testo intero resta nel suggerimento). Verificato a schermo in it, nl, de, ru, tema chiaro e scuro; invariato a 1920x1080.

## 1.5.9 - 2026-12-08

- **Messaggi dell'autore, anteprima delle grafiche in grande**: un clic su una grafica della pagina «Messaggi dell'autore» la sceglie e la apre ingrandita sopra la pagina (clic o Esc per chiudere), per vedere com'e' la cartolina prima di pubblicare.

- **Display, TUNE e SPLIT allineati**: i due pulsanti nel display compatto hanno la stessa altezza e il testo centrato (prima il testo risultava un po' piu' in alto).

- **Split con Hamlib, nuovi tentativi dopo il timeout (FT-2000)**: se la scrittura del modo del VFO di trasmissione va in timeout, rigctld si riconnette e per qualche decimo di secondo rifiuta tutto («I: parametro non valido (-1)»); ora frequenza e split si riprovano fino a 3 volte e lo split si accende al primo clic.

- **HamDRM, livello di uscita piu' alto di 1,5 dB**: il segnale DRM (molte portanti, media bassa rispetto al picco) risultava debole rispetto al tono SSTV; il picco massimo passa da 0,8 a 0,95 con lo stesso margine interno. Le prove di trasmissione (nessun taglio di sicurezza) restano verdi.
- **SSTV, menu laterale piu' largo con i pulsanti della stessa funzione affiancati**: la colonna di sinistra passa da 176 a 264 px; in Vista stanno uno accanto all'altro «Dimensione reale» e «Ripristina disposizione» (come gia' Originale e Pulita), in Trasmetti i due pulsanti del tono per i ripetitori, ogni gruppo con le sue etichette e nello stesso ordine di prima. Con la vista Pulita (due cursori) il menu entra tutto in 1400x800 senza barra di scorrimento laterale; le lingue lunghe (olandese, tedesco, russo, francese) vanno a capo dentro il pulsante, senza uscirne. La barra di stato sotto l'immagine non taglia piu' il testo a destra: se manca la larghezza va a capo.

- **SSTV, scheda «Trasmetti»: spettro e cascata del segnale trasmesso** (analogico e digitale HamDRM): durante la trasmissione, sotto la foto e prima della barra di stato, compare lo stesso grafico della sintonia digitale in ricezione (spettro da 200 a 2900 Hz con la cascata degli ultimi 8 secondi), cosi' si vede com'e' il segnale che parte. Sparisce a fine trasmissione (anche fermata o in errore) e lo spazio resta riservato, quindi il resto della pagina non salta; il riquadro e' lo stesso della ricezione (`Movable` «tune», stessa posizione scelta a mano). Motore: nuovo evento `tx_spec` (campi `spectrum`, `spectrum_step_hz`, ogni 0,1 s) calcolato in un thread a parte (`tx_spectrum` in `mode-sstv/src/service.rs`) con lo stesso `SpectrumMeter` della ricezione sui campioni dell'onda al ritmo dell'orologio: la catena di trasmissione e il PTT non sono toccati (l'onda e' copiata, non condivisa). Aspetto: spettro PIENO (silhouette riempita dal basso con sfumatura dai colori del tema, bordo luminoso, picchi che salgono subito e scendono in fretta, ridisegno a ogni fotogramma) e `tx_spec` ogni 0,05 s con media poco pesante (`SpectrumMeter::with_avg`, nuovo costruttore di `mode-dsstv`); disegno in `components/sstv/SpectrumFill.ts`, indipendente e riusabile dalla ricezione; l'immagine in Trasmetti e' un po' piu' piccola (`--sstv-below` 11,5 rem) per lasciare il posto sempre riservato. Documentato in `docs/api.md`. Testo nuovo `sstv.dtune.tx` in otto lingue. Prova `la_trasmissione_manda_lo_spettro_dell_audio_che_parte_e_poi_smette`. Non provato in onda: il grafico segue l'orologio dall'avvio e non tiene conto del ritardo del PTT.

- **SSTV analogico, grafico di sintonia reattivo e a silhouette piena**: l'istogramma parte ogni 40 ms (prima 100) e i cassetti calano in 160 ms (prima mezzo secondo); l'interfaccia ridisegna a ogni fotogramma con una breve interpolazione verso l'ultimo valore, la scala cala in 0,6 s e la curva e' una silhouette piena con tinta dalla frequenza (blu, verde, magenta) e bordo luminoso, via variabili CSS. Decodifica, AFC, correzione a mano e VIS invariati. Provato con prove automatiche e un banco di prova a schermo, non con segnale vero.

- **SSTV: quando la stazione smette di trasmettere la ricezione si chiude subito, senza righe di rumore**: prima, se il segnale spariva a meta' immagine, Aurora continuava fino a 30 secondi a disegnare righe di fruscio (il CAG della radio lo alza fino al livello del segnale) e in Robot 36 riempiva l'immagine. Ora, come MixW, dopo 4 righe di fila (e almeno un secondo) senza sincronismo e senza segnale SSTV la ricezione si chiude: si salva la parte ricevuta fino all'ultima riga buona e si torna in ascolto del prossimo VIS. Un buco di una o due righe (evanescenza) non interrompe l'immagine. Cambia anche il caso di un'interruzione lunga a meta' immagine (#93): l'immagine si chiude e, al ritorno del segnale, ne parte una nuova.

- **SSTV, «Salva» nella foto aperta con «Pulita» scriveva l'originale**: dal programma Windows il salvataggio passava da un collegamento di scaricamento della pagina web, un percorso che dentro il programma non e' affidabile (la stessa ragione per cui l'esportazione del log ha la sua finestra). Ora il motore stesso apre «Salva con nome» (`POST /sstv/images/{id}/save`) e scrive i byte dell'immagine che si vede: la pulita con l'ordine e la levigatezza dei cursori (nome `...-pulita.png`) oppure l'originale. Da telefono, rete o browser resta il collegamento di prima. «Rispondi» e «Rispondi con la sua foto» continuano a usare l'originale (voluto: sono la foto ricevuta da rimandare o da incorniciare, non la vista di pulizia).

- **Avviso «nessuna radio collegata» una volta sola** (#179, kn4yt): chi trasmette con il VOX di proposito (per esempio con un SignaLink) lo vedeva ogni due minuti; ora compare una volta sola a ogni avvio del programma.

- **CAT, modo FM e FM dati scritti nella radio** (#180, Les): in Impostazioni › Radio › «Modo scritto nella radio» (e «Modo per il CW») ci sono due scelte nuove, «FM» e «FM dati (DATA-FM / FM-D / PKTFM)», per l'SSTV e i dati sulle bande FM, per esempio la Yaesu FT-991 in DATA-FM. Hamlib scrive FM e PKTFM, FT-991(A) Link MD04 e MD0A, Cat4OM e Ham Radio Deluxe il nome che la radio dichiara (FM-D delle Icom con HRD: FM con il comando dei dati); TCI e OmniRig scrivono solo l'FM (l'FM dati non esiste li': il modo resta com'e', con un avviso nel registro una volta). Di fabbrica resta «Non cambiare».

- **Menu a tendina del cluster nascosti dietro al pannello delle impostazioni**: Banda, Modo, Spotter e gli altri filtri a scelta multipla si aprivano con z-index 60, sotto al pannello (1000) e quindi invisibili. Nuovo livello unico `--layer-menu` (90000, `styles/tokens.css`) per tutti i menu portati su `document.body` (filtri a scelta multipla, menu dei nominativi, menu delle colonne, campi extra del contest SSB, menu del contest); il menu dei filtri si apre sopra il pulsante se sotto non c'e' posto, resta dentro lo schermo e con Esc chiude solo lui.

- **SSTV, riquadri agganciati a una griglia come i widget di Zabbix**: l'immagine e la sintonia della ricezione (solo schermo da 1180x640 in su, mai su telefono) si spostano e si ridimensionano a passi di 8 px contando dall'angolo dell'area; un bordo entro 10 px da quello di un vicino (altro riquadro, riga di stato, scheda a destra, menu) o dell'area si allinea da solo (stesso bordo, stessa larghezza, a distanza di una luce `0.8rem`). Mentre si trascina il riquadro segue il mouse e un rettangolo tratteggiato mostra dove si fermera'; mai fuori dall'area utile (niente barre) e mai sopra un altro riquadro: se lasciato sopra un ostacolo va nel posto libero piu' vicino, altrimenti torna dov'era. Se la finestra si restringe i riquadri rientrano da soli (la disposizione salvata non si tocca e torna com'era quando la finestra si riallarga). Le disposizioni gia' salvate si leggono e si ripuliscono senza perderle; «Ripristina disposizione» invariato. La logica e' in `lib/sstvLayout.ts` (funzioni pure con prove in `lib/sstvLayoutGrid.test.ts`), le misure in `components/sstv/Movable.tsx`. Guida SSTV in sei lingue piu' nl e ru.

- **SSTV, vista «Pulita» in diretta**: l'immagine pulita dal rumore segue la ricezione riga per riga invece di aggiornarsi a scatti ogni 4 secondi. Prima l'interfaccia riscaricava ogni 4 s tutta l'immagine, che il motore rifiltrava da capo (0,37 s in Scottie e Martin, 1,5 s in PD 120, piu' la conversione in PNG): la parte pulita restava indietro di 4-6 s. Ora il motore pulisce solo le righe nuove e le ultime che dipendono da loro, in un thread suo e solo se la vista «Pulita» e' accesa, e le manda subito alla pagina (evento `rx_clean_rows`): 35-40 ms per riga in Scottie, Martin e Robot 36, 70 ms in PD 120, con righe che arrivano ogni 150-450 ms. A fine ricezione l'immagine si ripulisce tutta su piu' thread (al massimo meta' dei processori) e risulta identica a quella dell'archivio. Il filtro e' anche quasi due volte piu' veloce (somme delle finestre calcolate da capo, senza perdita di precisione nelle immagini grandi). Decodifica, sintonia e aspetto della pagina non cambiano. Da provare con un segnale vero.

## 1.5.8 - 2026-12-08

- **Caccia POTA, doppione consentito al cambio di parco** (#176 punto 3, Constantino): in Impostazioni › Modi › FT8 · FT4 › CQ speciali, con «Cerca il parco negli spot POTA» acceso, la nuova opzione «Consenti il doppione se la stazione ha cambiato parco» (spenta di fabbrica, `pota_park_dupes` in `data/online.json`) lascia che Wait and Pounce richiami una stazione gia' collegata in questa sessione quando negli spot POTA (letti senza errore negli ultimi 10 minuti) ha un parco diverso da quello di **ogni** QSO precedente con lei. Regola prudente: se il parco attuale o quello di un QSO precedente non si conosce (QSO di sessioni passate, stazione senza spot) resta il doppione; tornare in un parco gia' collegato non conta. Con l'opzione accesa il parco dello spot al momento del QSO si scrive nel QSO come `SIG`=POTA/`SIG_INFO` (record ADIF e UDP; non nel database del log, come `COUNTRY`). Nessuna richiesta di rete in piu'. Da provare dal proprietario.

- **Attivatore POTA, autospot opzionale** (#176, Constantino): in Impostazioni › Modi › FT8 · FT4 › Attivatore POTA si puo' permettere l'invio dello spot della propria attivazione a `api.pota.app` (spento di fabbrica, nessuna registrazione). «Spotta ora» (nella pagina e nel riquadro dell'attivazione) manda solo nominativo, parco, frequenza in kHz e modo (corpo JSON come gli altri programmi: `activator` = `spotter`, `source` «Aurora», commento «Aurora FT8»). Lo stesso parco sulla stessa frequenza non si rimanda prima di 60 s; i modi che POTA non conosce (FT2, FST4W, WSPR, JT9, JT4, SSTV...) non si spottano e Aurora lo dice. «Rimanda lo spot se cambio frequenza o modo» (spento di fabbrica) rimanda solo con un'attivazione in corso, dopo un primo spot manuale riuscito, con frequenza e modo fermi da 15 s e al massimo uno al minuto; all'avvio non manda niente. Ora ed esito dell'ultimo spot, con l'errore di POTA (stato HTTP e corpo troncato) se va male. Solo dal PC. Da provare in un'attivazione vera.

- **JTAlert collegabile (#173)**: Aurora parla a JTAlert il protocollo UDP di WSJT-X presentandosi come JTDX (Heartbeat, Status, Decode, Clear, QSO Logged, Logged ADIF) e, con «Accetta le richieste UDP» acceso, esegue i comandi che JTAlert rimanda: colori di sfondo e testo dei nominativi in Attivita' di banda e nella lista Rx (tolti quando arriva il nominativo senza colori, anche solo sull'ultima riga), risposta con il doppio clic (secondo «Risposte UDP accettate», di fabbrica solo CQ) e fermo della trasmissione. Reply e Highlight Callsign si leggono anche senza i campi in coda. Le prove automatiche usano pacchetti scritti byte per byte come quelli di JTAlert, ma con un JTAlert vero non e' ancora provato: JTAlert di solito cerca anche il processo e il file di configurazione di WSJT-X o JTDX, che Aurora non ha; se non si aggancia, i QSO arrivano al log con Logged ADIF o ADIF via UDP. Nuova voce della Guida «JTAlert: flusso UDP e colori dei nominativi». Provato con prove automatiche, non ancora sul campo.
- Correzioni di bug minori e piccoli miglioramenti.

## 1.5.7 - 2026-12-08

- **SSTV, il blocco menu + contenuto sta al centro della finestra larga** (#178, Luc): con la finestra larga il menu da 176 px, l'immagine 4:3, la sintonia e la colonna destra restano al centro invece che a sinistra; con la finestra stretta (blocco a tutta larghezza) nulla cambia. Misure, ordine, riquadri spostabili e strisce delle miniature in basso invariati.
- **Pulsanti a interruttore: lo stato acceso si vede subito**: AUTO del livello d'ingresso, AutoSeq, 1 QSO, Risp. a tutti, Bypassa, Salta Tx1, Tx/Rx Split, Wait and Call e gli altri interruttori accesi hanno ora il fondo pieno nel colore d'accento del tema (scurito, per il contrasto), il bordo d'accento ben marcato e il testo bianco, in tema chiaro e scuro; lo spento resta sobrio. Abilita Tx e AutoTX restano rossi.
- SSTV digitale (HamDRM): riquadro di sintonia sotto l'immagine ricevuta, come in EasyPal e QSSTV (#177). In alto lo spettro dell'audio da 200 a 2900 Hz, sotto la cascata degli ultimi secondi: i tre piloti di frequenza del segnale (725, 1475 e 1850 Hz, ricavati dalla mappa delle celle, uguali in A, B ed E) appaiono come tre righe ferme che con la sintonia giusta cadono sui marcatori. Agganciato si legge l'errore di sintonia stimato dal ricevitore (verde sul marcatore, ambra da correggere), accanto la barra della qualita' verde/rossa. Colori dal tema chiaro e scuro. Provato con segnali prodotti da Aurora, non ancora con un segnale vero in onda.
- **Livello d'ingresso, AUTO non si blocca piu' con il volume basso**: con il cursore Rx attorno all'8 % e il segnale debole (-47 dB) AUTO non alzava piu' il volume, perche' il passo del 12 % valeva meno dell'1 % minimo e veniva scartato. Ora c'e' un passo minimo dell'1 % e, con il segnale molto debole (picco sotto 0,05), la salita puo' arrivare al 40 % per volta. Prova automatica con cursore all'8 %.
- SSTV, strisce «Ricevute» e «Trasmesse»: tolta la barra di scorrimento grigia e i riquadri vuoti ai lati delle miniature. Ora ai due lati della striscia ci sono due freccette piccole e sottili (cerchietto con chevron, colori del tema chiaro e scuro, evidenziate al passaggio e con il focus, attenuate quando non c'e' altro da scorrere in quella direzione); il clic scorre di circa una pagina di miniature, restano rotella, frecce della tastiera, scorrimento a dito e trascinamento delle foto verso il compositore.
- SSTV: corretta la regressione della 1.5.5 per cui la vista «Pulita» non cambiava quasi nulla sulle immagini disturbate. Prima del filtro si tolgono i puntini colorati isolati (rumore impulsivo) e si ricostruiscono le righe rovinate o sfasate dalle righe vicine; le scritte e i colori di un'immagine buona restano come prima.
- **Guida aggiornata**: nuova voce su JTAlert con Aurora (porta, «Accetta richieste UDP», ADIF di riserva, non ancora provato dal vivo), Attivita' di banda nella pagina a blocchi e passo sulla sintonia digitale SSTV con i piloti; testi in sei lingue piu' olandese e russo.
- Correzioni di bug minori e piccoli miglioramenti.

## 1.5.6 - 2026-12-08

- **SSTV: menu laterale unico**: la pagina ha a sinistra una colonna (Trasmetti | Ricevi, Analogico | Digitale, Frequenza in kHz, Modo, Vista, in «Trasmetti» il gruppo Invio con Trasmetti, Annulla, Ripeti, Nuova, in fondo le Impostazioni SSTV) uguale in ricezione e in composizione, alta quanto la scheda di ricezione; a destra solo il contenuto, che riempie lo spazio (immagine sempre in 4:3, sintonia sotto con la stessa larghezza, anteprima del compositore, cronologie piu' grandi). Ricevi e Trasmetti hanno la stessa struttura: scheda principale 4:3 della stessa misura e nello stesso punto e una sola riga sottile di stato sotto (stato, modo riconosciuto, livello; in digitale spie e qualita'), senza testi esplicativi. Il nominativo del corrispondente sta in cima al pannello del compositore. Tolti l'interruttore dell'ascolto («Ascolto spento») e l'avviso «da questo dispositivo l'ascolto non parte da solo»: con la pagina aperta si ascolta sempre. Riquadro dell'immagine e della sintonia spostabili (striscia in alto) e ridimensionabili (bordo destro) con il mouse, disposizione ricordata nel browser e «Ripristina disposizione» nel menu; sui telefoni e nelle finestre strette il menu diventa un blocco compatto in alto. Controlli tutti nello stesso stile, in tema chiaro e scuro.
- **CAT, indirizzo CI-V in esadecimale (#173)**: il campo era numerico e chi scriveva «B2» (indirizzo della IC-7760, come sul manuale) si ritrovava «2» e la radio non rispondeva piu' a Hamlib. Ora accetta anche «B2», «B2h» e «0xB2» (lettere A-F, suffisso h o prefisso 0x = esadecimale; altrimenti decimale); 0 resta l'indirizzo di fabbrica del modello.
- Correzioni di bug minori e piccoli miglioramenti.

## 1.5.5 - 2026-12-08

- **SSTV, «Pulita» non rovina piu' le immagini buone**: con un'immagine ricca di dettaglio (una foto con scritte colorate in sovraimpressione) la pulizia scambiava il dettaglio per rumore e sbavava scritte e colori. Il rumore ora si stima dalle zone lisce dell'immagine e ogni punto non si sposta mai piu' di pochi gradi oltre il rumore stimato: un'immagine gia' buona resta com'era, quella rumorosa si pulisce ancora. Cursori «Ordine» e «Levigatezza» invariati.
- **SSTV, compositore: macro, riordino, livelli nascosti e foto ricevuta trascinata**: nella scheda Livelli il menu «+ Macro…» aggiunge un testo gia' compilato con un segnaposto (Mio nominativo {MYCALL}, Nominativo DX {CALL}, Locatore {GRID}, Rapporto {RST}, Nome {NAME}, Modo {MODE}, Data {DATE}, Ora {TIME}); le righe dell'elenco si trascinano per cambiare l'ordine di sovrapposizione (linea colorata dove cade, la riga in alto sta davanti; ▲ e ▼ restano per la tastiera); il pulsante ◉/○ e' diventato un occhio (barrato se il livello e' nascosto, riga barrata e attenuata) con suggerimento esteso: il livello nascosto non e' disegnato ne' trasmesso (anche i testi con segnaposto come {GRID}), resta nei modelli salvati e adesso anche riaprendo la pagina, perche' la composizione di lavoro (senza la foto ricevuta) si ricorda nel browser; l'ultima foto ricevuta si trascina dalle immagini «Ricevute» sull'anteprima e il riquadro con cornice si ferma dove la si lascia (resta il pulsante «+ Foto ricevuta» per il tocco). Guida con un passo nuovo, tutto in sei lingue piu' olandese e russo.
- **SSTV: riquadro di sintonia piu' chiaro e preciso**: l'istogramma dei livelli ha fondo scuro e tracciato acceso (ciano) con riempimento sfumato, interpolato a un punto per pixel invece dei blocchi; i tre segni (sincronismo 1200, nero 1500, bianco 2300 Hz) hanno etichetta con la frequenza, triangolino e linea tratteggiata che scende, e un pallino sulla punta piu' vicina (verde se e' allineata, ambra se va spostata); riquadro piu' alto. La scala verticale si adatta alla punta piu' alta con un po' di spazio sopra (non satura piu', anche con il segnale forte) e con il segnale debole si alza da sola. Funziona in tema chiaro e scuro; nessuna modifica all'AFC ne' al ricevitore.
- **Digimodi: «Inserisci QSO» piu' leggibile e con campi extra**: la riga principale (Nominativo, Nome, QTH, RST) ha caratteri fissi da 15 px e larghezze a misura del contenuto (il QTH «72015 Fasano (BR)» non si taglia piu', se la colonna e' stretta i campi vanno a capo). Sotto, una zona compatta con i campi scelti dal pulsante «Campi» (menu a spunte, scelta per dispositivo): Locatore, Prov./stato, Commento, QSL inviata e ricevuta si scrivono e vanno a log; Frequenza, Modo e Inizio UTC mostrano i valori con cui il QSO viene registrato; Paese, zona CQ e zona ITU vengono dal nominativo e sono solo da vedere. Di fabbrica: Locatore, Frequenza, Modo, Commento. Nella barra del riquadro anche «Salva» (registra come Invio, con tutti i campi) e «Pulisci» (svuota i campi non ancora registrati); due Esc di seguito entro mezzo secondo fanno lo stesso, un Esc solo fa quello di sempre. Il rotore parte sotto il riquadro. Testi in sei lingue, olandese e russo; un passo nella Guida. Non registrabili oggi e quindi lasciati fuori: potenza, IOTA, POTA/SOTA/WWFF, nome dell'operatore, ora di fine, seriali fuori dal contest.
- **SSTV: barra di trasmissione su una riga sola**: in digitale (HamDRM) niente piu' riquadro con titolo e menu con l'etichetta sopra; robustezza e banda sono due menu con l'etichetta davanti, poi il corrispondente (campo stretto con segnaposto) e un pulsante ⚙ per le opzioni avanzate, che si aprono in un riquadro sotto la barra (si chiude con un clic fuori o Esc). Stessa logica in analogico (etichetta «Modo» davanti al menu). Larghezze al contenuto, altezza dei controlli uguale a quella degli altri; la barra passa da circa 128 a 46 punti di altezza.
- **FT8/FT4: modificatore del CQ scritto a mano e tre scelte rapide**: nella riga del Tx6 un piccolo campo per la parola dopo «CQ» (POTA, DX, SOTA, 000...) con tre scelte rapide accanto (di fabbrica POTA, DX, SOTA; clic destro per salvarci il valore del campo). Maiuscole e spazi li sistema Aurora; ammessi da 1 a 4 lettere A-Z oppure 3 cifre, come vuole il messaggio standard: un testo che non entra, o un nominativo composto, da' un avviso chiaro e non cambia niente, invece di uscire come testo libero troncato. «pota» da' «CQ POTA IU3ABC IO91». Ultimo valore e scelte restano alla riapertura (riconvalidati). Il campo non trasmette da solo. Anche il comando CQ dell'API accetta ora le 3 cifre e toglie gli spazi; un modificatore scelto vale piu' del CQ scritto a mano prima. **Cambio di comportamento**: con un modificatore scelto il CQ scritto a mano nel file `tx6-cq.txt` non si usa piu' (sostituisce la richiesta di un CQ POTA automatico, #176).
- **SSTV digitale (HamDRM) piu' chiaro, come in QSSTV ed EasyPal**: il selettore dice «Digitale (HamDRM)» con il sottotitolo «compatibile con QSSTV e EasyPal» e la ricezione spiega in breve la differenza fra analogico e digitale (niente VIS, si sceglie a mano). In ricezione: spie di sincronismo TIME/FRAME, FAC e MSC, livello dell'audio in dB, QAM, protezione e interleave del corrispondente, griglia verde/rossa dei segmenti ricevuti e mancanti. In trasmissione «Opzioni avanzate» (solo dal PC): QAM 4/16/64, interleave corto/lungo, protezione alta/normale, Reed-Solomon nessuno/RS1-RS4, con i consigli di QSSTV per HF e VHF/UHF e i byte massimi dell'immagine; di fabbrica tutto come prima. La compatibilita' in onda con QSSTV ed EasyPal non e' ancora provata.
- Correzioni di bug minori e piccoli miglioramenti.

## 1.5.4 - 2026-12-08

- **Cartolina dell'aggiornamento: niente piu' pagina «connessione non privata»**: i pulsanti della cartolina (Aggiorna ora, Chiudi) aprivano `https://aurora-update/`, un nome che in alcune reti aziendali si risolve davvero e mostrava l'errore del certificato. Ora usano uno schema proprio (`aurora-update://`) che non passa mai dalla rete.
- Correzioni di bug minori e piccoli miglioramenti.

## 1.5.3 - 2026-12-07

- **Modo della radio dallo spot anche con Cat4OM, TCI e OmniRig (#175)**: l'opzione «Al clic su uno spot imposta anche il modo della radio» (Impostazioni › Stazione › Radio, spenta di fabbrica) non e' piu' solo per Hamlib. Cat4OM scrive `setMode` col nome che la radio dichiara, TCI `modulation:` (FM come `nfm`), OmniRig `Mode` se lo rende scrivibile per la radio; stesso ordine modo-frequenza-modo, mai in trasmissione. Con FT-991(A) Link e Ham Radio Deluxe l'opzione resta nascosta (`rig_control::cat::SpotModeError`, `cat_config::writes_spot_radio_mode`, `lib/spotOptions.ts`).
- **Messaggi dell'autore firmati e piu' ricchi**: formato 2 firmato Ed25519 con la chiave dell'autore (privata fuori dal repository, pubblica in `lib/ownerMessage.ts`, `servizi/rapporti/src/firmati.ts` e `agent.rs`); Aurora, l'agente nel tray e il servizio controllano la firma; i messaggi senza firma valgono solo se creati prima del 2026-12-08. Destinatari per lingua (tutti, solo queste, tutte tranne), 20 grafiche distinte e uguali in anteprima, in Aurora e nel tray (Normale, Natale, Anno nuovo, Pasqua, Aggiornamento, Avviso di servizio, Donazioni, Contest, Compleanno, Novita', Ringraziamento, Avviso importante, Meteo spaziale, Estate, Notte, Minimale, Radio d'epoca, Aurora boreale, Evento, Sondaggio; regole generate dalla stessa tabella), scelta da miniature vere, posizione in basso a destra o al centro, misure piccola/media/grande o libere 300-640 x 180-520, icona (emoji o immagine dal sito o da GitHub), fino a 3 pulsanti, «Non mostrare piu'» per serie condiviso fra Aurora e tray (`aurora-messaggi-serie-nascoste` in `ui-settings.json`), scadenza obbligatoria entro 60 giorni, animazione leggera (ferma con «riduci movimento»).
- **Pagina «Messaggi agli utenti»**: chiave di firma da file `.pem` tenuta solo in memoria, anteprima fedele (stessa cartolina) in tutte le otto lingue, prova solo su questo PC, conferma in due passi, ritiro rapido, registro delle operazioni.
- **Servizio dei messaggi** (`servizi/rapporti`): migrazione additiva `0007_messaggi_firmati.sql`, `?l=` per la lingua (le versioni vecchie ricevono solo i messaggi per tutti), `POST /v1/messaggi/<id>/ritira`, `GET /v1/messaggi/registro`; le colonne di sempre restano riempite per le versioni gia' installate.
- **Corretto: icona emoji delle cartoline trattata come immagine** (espressione regolare in `AgentPopup.tsx`).
- **Log SSTV: frequenza e ora del momento in cui arriva il nominativo**, non del salvataggio; senza CAT (frequenza 0) si sceglie la banda invece di salvare il QSO senza banda (`components/sstv/LogCard.tsx`).
- Novita' per #174 (avviso PC lento) e #171 (pagina SSTV centrata), gia' nel CHANGELOG della 1.5.0.
- **WSPR/FST4W, Attivita' di banda vuota con i filtri accesi (#172)**: i messaggi beacon («NOMINATIVO LOCATORE POTENZA») non hanno CQ ne' secondo nominativo, quindi «solo CQ», «nascondi non standard», «ha locatore», le novita' e la Whitelist nascondevano ogni riga; nei modi beacon la lista ora li ignora (`beaconFilters`), gli altri filtri restano. Prova vitest.
- **Locandina delle donazioni come opzione**: Impostazioni › Informazioni › «Mostra la richiesta di donazioni all'avvio» (`aurora-locandina-donazioni-attiva`, accesa di fabbrica, per dispositivo); spenta non compare mai, riaccesa segue le regole di prima; nessun contatore o dato in piu'.
- Correzioni di bug minori e piccoli miglioramenti.

## 1.5.2 - 2026-12-07

- **Locandina delle donazioni all'avvio**: finestra al centro con sfondo scurito (`DonationPoster.tsx`, `lib/donationPoster.ts`, `styles/donation.css`), testo approvato in otto lingue, «Dona con PayPal» apre https://aurora.iu3wjq.com/sostieni/ nel browser. «Magari piu' tardi», × o Esc = di nuovo fra 90 giorni; «Ho gia' donato» = mai piu'; al massimo 4 comparse; la comparsa si conta quando si mostra (chiudere il programma vale «piu' tardi»). Solo nella finestra principale del PC, solo sulla pagina Stazione, con Tx spenta e nessuna trasmissione per 8 s e nessun'altra finestra modale aperta (aspetta che si chiuda); mai sul telefono. Esc chiude senza fermare l'evento (resta lo STOP TX). Stato nell'archivio locale `aurora-locandina-donazioni`. Prove vitest con orologio finto.
- Correzioni di bug minori e piccoli miglioramenti.

## 1.5.1 - 2026-12-07

- **QSL Manager in una finestra a parte** (secondo schermo), come SSTV, WEFAX e Rotore: nuovo elemento `qsl` delle finestre a parte (`ItemId`, `ITEM_IDS`, titolo, Impostazioni › Aspetto e avvisi › Finestre), pulsantino nella testata della pagina; nella finestra principale resta la nota con «Mostra la finestra» e «Rimetti nella finestra principale». Nella finestra a parte niente collegamento «Log» (non porterebbe via la pagina). Prova vitest.
- **Cartoline dei messaggi dell'autore: collegamento visibile e cliccabile**: il link del messaggio c'era solo dietro il pulsante «Apri» e l'anteprima della pagina «Messaggi agli utenti» non lo passava proprio. Ora sotto il testo compare il nome del sito (solo indirizzi http/https) cliccabile, il pulsante principale e' largo, e nel programma per Windows entrambi passano dal browser di sistema (link veri con `target=_blank`, nel tray `aurora-link`); cartolina del tray piu' alta quando c'e' il collegamento, testo lungo che va a capo e scorre invece di essere tagliato. Anteprima e riquadro «Come la vedranno» con il collegamento. Prove vitest e Rust.
- **SSTV digitale: solo le frequenze del piano IARU R1**: tolte dal selettore della banda 3,733, 7,173 e 14,233 MHz (abitudini della comunita', non del piano); restano i centri immagini 3,735, 7,165, 14,230, 21,340, 28,680 MHz. La frequenza della pagina SSTV e del QSO nel log era gia' quella letta dalla radio (anche girando la manopola): nessuna modifica.
- Correzioni di bug minori e piccoli miglioramenti.

## 1.5.0 - 2026-12-07

- **Spot del cluster: anche il modo della radio, se lo vuoi** (richiesta di Roberto, IZ3JZ, #175): nuova opzione «Al clic su uno spot imposta anche il modo della radio» in Impostazioni › Stazione › Radio (solo con Hamlib, spenta di fabbrica, vale sul dispositivo). Un clic dell'operatore su uno spot SSB, CW, FM o AM porta la radio sulla frequenza e nel modo dello spot: SSB in LSB sotto i 10 MHz (60 m in USB) e in USB da 10 MHz in su. FT8, FT4 e gli altri modi restano come prima. `/commands/frequency` accetta `radio_mode` (USB, LSB, CW, FM, AM): modo, frequenza, di nuovo modo se il cambio di frequenza lo ha riportato a «Modo per FT8/FT4»; mai in trasmissione; se il modo non si scrive la frequenza resta e un avviso lo dice.
- **Pagina «HRDLOG.net» nelle Impostazioni con tutte le funzioni del servizio** (famiglia Log, cluster e servizi): invio dei QSO (chiavi e valori salvati invariati), modifica (`Cmd=UPDATE` con la chiave di com'era il QSO) e cancellazione (`Cmd=DELETE`) su HRDLOG.NET dei QSO gia' inviati quando li correggi o li cancelli nel log (mai per i QSO mai inviati, mai per «svuota il log» o «nuovo log»), stato «in onda» (`OnAir.aspx`) solo con la radio collegata, al cambio di frequenza o modo al piu' ogni 30 s e un battito ogni 5 minuti, con un interruttore per ogni dato (frequenza e modo, radio, posizione, messaggio nella chat pubblica, una volta per testo) e avviso sulla privacy, invio via UDP per i contest (porta 4739, mai insieme all'invio normale). Tutto spento di fabbrica. Risposte lette come nella specifica del sito (`<insert>` con `<id>`, «Unknown user», `<update>`, `<delete>`, «Unable to find QSO»), con prove su server locali finti; coda con il campo `op` (le code salvate prima restano valide); esiti nuovi `hrdlogair` e `hrdlogudp` nello stato. «Prova» non manda niente al sito.
- **SSTV digitale (HamDRM): ricezione e trasmissione vere** (#164): nuovo crate `core/crates/sstv-hamdrm`, l'adattatore che mette il ricevitore a flusso e il trasmettitore di `mode-dsstv` dietro il tratto `DigitalBackend` del servizio SSTV, installato all'avvio al posto di `PendingDigital`. Ingresso 12 -> 48 kHz con tre zeri fra i campioni (il filtro della banda base del ricevitore fa da interpolatore), uscita 48 -> 12 kHz tenendo un campione ogni quattro dopo il passa-banda. Trasmissione con robustezza e banda delle impostazioni, 16-QAM e Reed-Solomon RS2, al massimo 120 s (l'immagine si riduce e si comprime quanto basta), stessa catena, PTT, Abilita Tx e Stop dell'analogico. Ricezione: aggancio, segmenti, qualita' dai pacchetti recenti, immagine completa in cronologia (`hamdrm`), parziale se leggibile (solo file senza RS), e a fine trasmissione i segmenti mancanti con il BSR pronto: «Invia BSR» nella pagina (`POST /api/v1/sstv/tx?mode=hamdrm&bsr=true`). Un BSR ricevuto si annota soltanto (niente trasmissione automatica). Il servizio non tiene piu' il mutex del ricevitore digitale in `snapshot()` (disponibilita' in variabili atomiche) ne' durante la codifica (tratto `DigitalEncoder` usato senza lock). Prove: anello completo trasmissione -> rumore -> ricezione attraverso il servizio, file incompleto con BSR, stato che non aspetta il ricevitore.
- **Foto della stazione anche da HamQTH** (richiesta di Les, G0JEI, #162): senza abbonamento XML di QRZ la foto puo' arrivare da HamQTH (gratuito). Nuova opzione «Foto della stazione in QSO (HamQTH)» (`HamQTHPhoto`, spenta di fabbrica) nel riquadro «Ricerca HamQTH» di Impostazioni › Log, cluster e servizi › Servizi online. Il motore legge `<picture>` dalla risposta di HamQTH e la scarica con la stessa `PhotoCache` della foto QRZ (solo https su hamqth.com o suoi sottodomini, redirezione solo sullo stesso servizio, max 2 MB, solo `image/*`, User-Agent di Aurora, tempi massimi, memoria e riprova dopo un'ora); `photo_url_ok` diviso in `qrz_photo_ok`/`hamqth_photo_ok`, piu' stretto (rifiuta anche barre rovesciate, `%`, punti in testa/coda nel nome del server). QRZ resta prima se ha la foto, poi HamQTH (HamQTH si interroga anche con le QSL gia' note). Senza foto la finestrella dice perche' anche per HamQTH (`photo_reason_hamqth`: non configurato, nominativo sconosciuto, nessuna foto, errore) e con HamQTH mostra «Data provided by HamQTH.com» come chiede il servizio. Testi, Guida e Novita' in otto lingue; prove Rust e vitest.
- **SSTV digitale (HamDRM) nella pagina SSTV, scelto a mano** (#164): nella testata i pulsanti «Analogico» e «Digitale» (come in QSSTV: HamDRM non ha VIS). Impostazioni `family` e `digital` (robustezza A/B/E, banda stretta/larga) in `sstv.json` e in `PUT /api/v1/sstv`; trasmissione con `POST /api/v1/sstv/tx?mode=hamdrm`. Nel compositore robustezza e banda al posto dei modi (immagine 320x240, niente FSK ID ne' tono), nella ricezione aggancio, segmenti e qualita' al posto della sintonia; le immagini digitali stanno nella stessa cronologia con modo `hamdrm`. Il servizio parla con il ricevitore/trasmettitore digitale attraverso il tratto `DigitalBackend` (audio a 12 kHz): per ora c'e' solo l'implementazione provvisoria `PendingDigital`, che non riceve e rifiuta la trasmissione (`409 digital_unavailable`), e la pagina lo dice. Frequenze del digitale nel selettore della banda (centri immagini IARU R1 preferiti, 3733/7173/14233 accanto, da verificare). Guida in sei lingue piu' olandese e russo; la voce delle Novita' e' pronta in `NOVITA_PROSSIMA` per il rilascio.
- **Avviso «il PC decodifica lentamente» chiuso: non torna a ogni riavvio** (I4oqa, #174): chi e' gia' alla profondita' Veloce non ha altro da togliere e la scheda gialla ricompariva a ogni avvio. Chiusa, resta chiusa per la stessa profondita' per una settimana, anche dopo il riavvio.
- **Pagina SSTV: contenuto centrato e «Sintonia» piu' larga** (proposta di Luc, ON7KEC, #171): ricezione e composizione al centro della finestra, indicatore di sintonia largo come l'immagine con storico piu' alto. Solo CSS, controllato in tema chiaro e scuro a piu' larghezze.

## 1.4.0 - 2026-12-07

- **#170 Niente secondo RR73 (o RRR) dopo il 73 dell'altro** (F1DSZ, G0JEI, 1.3.0): con AutoSeq il periodo di trasmissione comincia a 14,1 s, prima che arrivi la decodifica del periodo appena finito (~15,4 s). Dopo il nostro RR73 la sequenza ripartiva cosi' con un secondo RR73 (anche se dall'altro non arrivava niente, contro la regola della 0.11.184) e, quando la decodifica portava il suo 73, lo lasciava finire (scelta della #71). Ora la ripetizione della chiusura (Tx4, RR73 o RRR) aspetta la decodifica: con il 73 non parte niente e il PTT non si accende; con un suo R+rapporto ripetuto l'RR73 parte subito dopo la decodifica (~1 s piu' tardi); con la casella RRR e nessun 73 l'RRR si ripete come prima, dopo la decodifica.
- **Log molto grande: niente piu' picchi di memoria**: le schede Statistiche, Matrice DXCC e Mappa rileggevano tutto il log a ogni richiesta (con 106.000 QSO, 685 letture in due giorni e la memoria fino a oltre 2 GB, con un blocco della finestra di 166 s nel rapporto E717EC9C). Ora rileggono solo se un file ADIF, il database di Log4OM2, il log interno o il filtro sono cambiati.
- **Stazione vuota con la finestra stretta**: tra la soglia del telefono e circa 1024 px di larghezza la pagina Stazione mostrava solo la testata e il tabellone a blocchi alto 0 (pagina vuota). La catena di altezze della pagina era impostata solo da 64rem in su; ora vale anche sotto (`stazione-adattabile.css`). Provata a 800 e 850 px in tema chiaro e scuro.
- **QSL Manager: si apre sull'ultimo servizio usato** (#164, Luc): «Cerca e segna» non parte piu' dal servizio «QSL» (carta), dove tutto e' «N» e sembrava vuoto, ma dall'ultimo servizio scelto, ricordato fra un'apertura e l'altra; al primo avvio si apre su LoTW. Un valore salvato non valido si ignora. La scheda delle cartoline resta sul servizio carta.
- **#165 Doppler dei satelliti anche fuori dalla pagina**: nella pagina Satelliti, sotto «Correggi il Doppler sulla radio», nuovo tasto con LED «Doppler in secondo piano» (spento di fabbrica). Acceso, il Doppler continua a muovere la radio anche con un'altra pagina di Aurora in primo piano (per esempio FT4 sul RS-44) finche' il satellite tramonta o si spegne il Doppler o il tasto; lo split del Doppler si toglie come prima al tramonto. Spento, tutto come prima (il Doppler si ferma 30 s dopo aver lasciato la pagina). Non parte da solo all'avvio (serve aprire la pagina Satelliti una volta) e in secondo piano non scrive nulla alla radio mentre trasmette. Nelle altre pagine, in alto, la spia «DOPPLER» lampeggia mentre il Doppler muove la radio in secondo piano (un clic porta alla pagina Satelliti). Nuova impostazione `doppler_background` e rotta `GET /api/v1/sat/doppler`.
- **LoTW: scarico automatico ogni 30 minuti, fisso**: con «Scarico automatico» acceso (resta spento di fabbrica) il primo scarico delle conferme parte 30 minuti dopo l'avvio di Aurora e poi ogni 30 minuti; dopo un errore la pausa cresce come prima. La voce «Ogni (minuti)» non c'e' piu' (un valore salvato si ignora, senza errori). La pagina mostra l'ora del prossimo scarico automatico; «Scarica ora» resta a mano (al massimo uno ogni 5 minuti). In `GET /api/v1/lotw-download` i nuovi campi `intervalMin` e `nextAuto`; tolta la voce `LoTWDownloadMinutes`. Testi e Guida in otto lingue.
- **#162 Foto di QRZ che non compare**: con «Foto della stazione in QSO» accesa la finestrella restava vuota (non compariva proprio) quando QRZ non dava la foto, e non si capiva perche'. QRZ manda il campo della foto solo agli abbonati XML: senza abbonamento la «Prova» riesce lo stesso ma la foto non arriva mai. Ora, durante un QSO, la finestrella dice il motivo: ricerca QRZ non configurata, abbonamento XML mancante, nominativo sconosciuto a QRZ, nessuna foto per quel nominativo, ricerca non riuscita o foto non scaricata; × nasconde il messaggio (per i motivi che valgono per tutti fino alla chiusura). Nuovo campo `photo_reason` in `GET /api/v1/callsign/{call}`. Testi, descrizione e Guida in otto lingue.
- **#166 Cascata bianca dopo che la finestra sparisce un attimo**: quando WebView2 riavvia il processo grafico (la finestra lampeggia) il dispositivo WebGPU o il contesto WebGL2 della cascata si perdevano e la cascata restava bianca mentre lo spettro sotto continuava. Ora la perdita si riconosce e la cascata si ricrea da sola su un canvas nuovo, con la storia gia' ricevuta (al massimo cinque volte al minuto, poi il messaggio «non supportato»); ogni perdita lascia una riga nel registro della pagina, nel pacchetto di assistenza.
- **Installatore: Windows a 32 bit e cartelle non adatte** (pacchetto B2FEF46F): la prova di scrittura della cartella scelta usava un nome con un carattere di controllo (non valido su Windows) e falliva sempre, proponendo la cartella dell'utente anche quando non serviva; ora usa `Aurora-prova-scrittura.tmp`. L'installatore x64/arm64 su Windows a 32 bit si ferma subito con un messaggio chiaro (otto lingue), il motivo nel registro e nel rapporto anonimo, codice di uscita 3 in modo silenzioso. Se la cartella scelta (anche quella ripresa dall'installazione precedente o data con /D=) e' la radice di un disco, il profilo dell'utente, C:\Users, Desktop, Documenti, AppData, Windows, System32 o Program Files, si aggiunge «\Aurora».
- Correzioni di bug minori e piccoli miglioramenti.

## 1.3.0 - 2026-12-06

- **#164 Log: colonne per servizio e piu' largo**: nella pagina Log al posto della colonna «Conferma» con un solo servizio c'e' una colonna per ogni stato (QSL TX/RX, LoTW TX/RX, eQSL TX/RX, QRZ.com TX/RX, Club Log TX, HamQTH TX, HRDLog TX), senza date (restano nella finestra di modifica); Y in verde e N in rosso con la lettera sempre scritta, R/Q tratteggiate. Il pulsante «Colonne QSL» apre le caselle per servizio (QSL di carta, LoTW, eQSL, QRZ.com, invio) con «Tutte»/«Nessuna» per gruppo; di fabbrica QSL di carta e LoTW; la scelta resta ricordata. La pagina usa tutta la larghezza e le celle sono piu' strette. Guida e traduzioni in otto lingue.
- **QSL Manager (tappa 1)**: nuova pagina «QSL» nel menu delle pagine (e pulsante «QSL Manager» nella pagina Log), solo sul PC. «Cerca e segna»: servizio (QSL, eQSL, LoTW, QRZ.com, HamQTH, HRDLog, Club Log), stato inviata e ricevuta (Si', No, Richiesta, In coda, Ignora, non indicata, tutto tranne Si'), date, banda, modo e nominativo anche parziale; tabella con inviata/ricevuta/via/date del servizio, selezione a righe, «Seleziona tutti i trovati»; azioni a gruppi su inviata o ricevuta con data (oggi o scelta) e via per la carta, con conferma. Scrive solo il servizio scelto, «confermato» si ricalcola; «In coda» solo sull'inviata (ADIF). «Registra cartoline»: nominativo anche parziale, spunta dei QSO, data e via, Salva = QSL di carta ricevuta (o inviata). «Scarica da LoTW»: lo stesso riquadro della pagina «LoTW: conferme». API `GET /api/v1/log/qsl` e `POST /api/v1/log/qsl/mark` (transazione unica). Guida e traduzioni in otto lingue.
- **#142 Cambio radio dal pulsante CAT**: con almeno un profilo radio salvato (Impostazioni › Stazione › Radio, «Profilo») e un collegamento diverso da Cat4OM, il pulsante «CAT» della barra dei comandi ha a destra tre lineette che aprono la tendina dei profili (quello in uso segnato): sceglierne uno lo carica e ricollega la radio da solo, come «Carica» più «Collega». Cambia solo il collegamento (sistema, porta, modello): frequenza, modo e potenza non vengono scritti. Spento durante la trasmissione, mai da solo all'avvio, usabile da tastiera, avviso se il cambio non riesce; senza profili il pulsante resta com'era; non c'è sul telefono. Guida e traduzioni in otto lingue.

## 1.2.0 - 2026-12-06

- **Conferme per servizio come in Log4OM**: per QSL di carta, eQSL, LoTW, QRZ.com, HamQTH, HRDLog e Club Log il log tiene inviata e ricevuta (valori ADIF Y si', N no, R richiesta, Q in coda, I ignora), con data e via (bureau, diretta, elettronica, manager) facoltative; HamQTH, HRDLog e Club Log solo inviata. Nella finestra «Correggi o cancella il QSO» la scheda «Conferme (QSL)» con la tabella servizi x Inviata/Ricevuta (verde Si', giallo No, R/Q tratteggiate, un clic commuta Si'/No) e «Gestisci conferma» per stato, data (con la spunta) e via del servizio scelto. Nella pagina Log le colonne Conferma, Inviata, Ricevuta, Via inviata, Via ricevuta, Data inviata, Data ricevuta (una conferma per riga: la ricevuta con priorita' LoTW, eQSL, QSL, QRZ.com, altrimenti l'inviata) e il filtro dei confermati. «Confermato» (diplomi, DXCC, colori, filtri, API) ora si calcola: almeno una ricevuta Si' tra QSL, eQSL, LoTW e QRZ.com; togliere la carta non toglie piu' LoTW. Lo scarico da LoTW scrive solo «LoTW ricevuta» e la data; l'invio con TQSL, QRZ.com, Club Log e HRDLOG.NET segna «inviata» con la data. Log interno alla versione 9: i QSO gia' confermati restano confermati (la fonte non era registrata: con la QSL di carta non indicata o ricevuta la conferma va alla carta, con la carta indicata ma non ricevuta va a «LoTW ricevuta»). Gli invii fatti con TQSL prima di questa versione non erano registrati per QSO e non diventano «LoTW inviata». ADIF in lettura e scrittura: QSL_SENT/RCVD, QSLSDATE/QSLRDATE, QSL_SENT_VIA/QSL_RCVD_VIA, EQSL_QSL_SENT/RCVD e date, LOTW_QSL_SENT/RCVD e date, QRZCOM_QSO_UPLOAD/DOWNLOAD_STATUS e date, HAMQTH/HRDLOG/CLUBLOG_QSO_UPLOAD_STATUS e date. API: `services` e `confirmed` nei QSO, `services` nella correzione. Traduzioni in otto lingue.
- **Scarico delle conferme da LoTW**: nuova pagina Impostazioni → Log, cluster e servizi → «LoTW: conferme» con utente e password di LoTW (password protetta su questo PC), «Prova accesso», «Scarica ora» (al massimo uno ogni 5 minuti), scarico automatico spento di fabbrica (ogni 30-1440 minuti, 60 di fabbrica, con pausa crescente dopo un errore) e l'esito dell'ultimo scarico. Usa l'interfaccia ufficiale ARRL e chiede solo le conferme nuove dall'ultimo scarico; le conferme segnano «confermato» i QSO gia' nel log (nominativo, banda, ora entro 15 minuti, modo o gruppo), senza crearne o cancellarne; etichette «nuovo» aggiornate senza riavvio. Guida e traduzioni in otto lingue.
- **#162/#163 Stato USA e QSL di carta nel QSO**: nelle finestre «Correggi o cancella il QSO» e «Aggiungi QSO» (pagina Log, pannello Log e sua finestra staccata, «Log QSO» dei Comandi) la casella «Stato (USA)» (ADIF STATE, fino a 3 lettere o cifre, maiuscolo mentre si scrive, vuoto ammesso) e i menu «QSL inviata» e «QSL ricevuta» (Si'/No/—, ADIF QSL_SENT e QSL_RCVD); lo Stato anche nella finestra che chiede di registrare un QSO concluso. Log interno alla versione 8 (colonne `qsl_sent`, `qsl_rcvd`), `LogEntry` con `state` e le QSL, rotte `GET/PATCH/POST /api/v1/log/qsos` con controllo e messaggio chiaro; la correzione riscrive STATE e QSL anche in `aurora_log.adi` (e in `AURORA_EXPORT_FILE`), l'esportazione ADIF li porta, l'importazione rilegge le QSL. Con QSL ricevuta «Si'» il QSO conta subito come confermato per paesi e griglie (colonna `confirmed`, «gia' lavorati» riletti senza riavvio). Guida e traduzioni in otto lingue.
- **Diagnosi delle etichette che mancano**: nel registro finiscono le prime 40 decodifiche senza etichetta con paese noto (testo, banda, modo, paese), per capire perche' a volte un paese nuovo per la banda non ha «NEW BAND». Nessun cambio visibile.
- **SPLIT nel display a disposizione unica e nella riga compatta**: nella 1.1.0 il tasto SPLIT stava solo sotto TUNE del display esteso, ma con la disposizione unica (TUNE dentro il display) e con lo schermo stretto non compariva. Ora c'e' anche li' (accanto a TUNE), e dopo gli altri stili di display; stesso comportamento: acceso giallo, spento neutro, un clic commuta.
- Impostazioni: nelle pagine a griglia (per esempio «LoTW: conferme») il campo della password e' largo come gli altri campi.

## 1.1.0 - 2026-12-05

- **#162 Log di un altro programma (ADIF)**: Impostazioni › Log, cluster e servizi › File, riquadro «Log di un altro programma (ADIF)» (spento di fabbrica): ogni QSO registrato si aggiunge in coda al file ADIF scelto (pulsante «Scegli…» con la finestra dei file del PC, «Prova» che controlla senza scrivere QSO). Il file non si riscrive mai: intestazione solo se e' nuovo o vuoto, a capo prima del record se manca, lo stesso QSO (nominativo, data, ora al minuto, banda, modo) non si scrive due volte (controllo sugli ultimi 256 KB), errori come testo e mai panico. Lo stesso controllo vale anche per `aurora_log.adi`, la copia della cartella e `AURORA_EXPORT_FILE` (invariata). Il file esterno non entra nella cancellazione/correzione dei QSO (Aurora non tocca il resto del log altrui). Voci `ExtAdifEnabled`, `ExtAdifFile`, rotta `POST /api/v1/ext-adif/choose`, prova `extadif`.
- **#162 Nome e QTH dal callbook**: «Aggiungi nome e QTH ai QSO» (c'era, accesa di fabbrica ma attiva solo con QRZ.com/HamQTH configurati) ora scrive anche locatore, stato e paese **solo se mancano**, con un tempo massimo di 2,5 s in tutto (prima 2,5 s per servizio). Nuovo campo `country` del QSO: `COUNTRY` nei record ADIF (file e UDP), non nel database del log.
- **#162 Foto della stazione da QRZ.com**: voce «Foto della stazione in QSO (QRZ.com)» (`QrzPhoto`, spenta di fabbrica) nel riquadro della ricerca QRZ.com (Servizi online): durante un QSO, se QRZ da' la foto (campo `image`), finestrella in basso a destra, × la nasconde per quel nominativo. La foto la scarica il motore (`GET /api/v1/callsign/{call}/image`): solo https su domini di QRZ, User-Agent di Aurora, al massimo una redirezione e solo verso un indirizzo ammesso, al massimo 2 MB e tipi immagine, una richiesta per foto (in memoria, anche «nessuna foto» per un'ora); senza foto 404 e niente a schermo. Solo sul PC.
- **Pulsante SPLIT sotto TUNE sempre presente con lo split scelto**: con lo split delle impostazioni CAT diverso da «Nessuno» il pulsante c'e' anche quando la radio e' in simplex (neutro) e diventa giallo quando la radio e' in split. Un clic lo spegne (come prima) o lo accende come prima di una trasmissione con «Radio (split vero)»: VFO di trasmissione sulla ricezione piu' la frequenza audio di Tx (stesso XIT, modo di ricezione nel VFO di trasmissione con il ripiego A=B e la pausa dopo un `X` lento), ricezione e modo invariati. Solo su clic, mai in trasmissione, mai sopra lo Split DX di uno spot; con «Simulato» il clic spiega perche' la radio resta in simplex. Rotta `POST /api/v1/cat/split-on`.

## 1.0.0 - 2026-12-05

- **Aurora 1.0: la versione ufficiale.** Dopo la 0.11.400 si passa al versionamento standard: 1.0.x per le correzioni, 1.1, 1.2... per le funzioni nuove. Impostazioni e log restano quelli di sempre; l'aggiornamento automatico confronta le versioni per numero e vede la 1.0.0 come piu' recente della 0.11.400.
- Cascata: le parentesi Tx e Rx del righello coincidono con le barre sopra (erano sfalsate di mezza larghezza).
- CAT: un ROS impossibile (oltre 50, per esempio 105,71 letto a meta' commutazione, pacchetto 8C26C74C) si scarta e non ferma piu' la trasmissione.

## 0.11.400 - 2026-12-05

- Trasmissione in ritardo di 5 secondi con «Split: Radio» su radio che non rispondono al comando del modo del VFO di trasmissione (FT-2000 con Hamlib, pacchetto 4A5BA12A: `X` andava in timeout a ogni trasmissione e l'audio partiva a 5 s dall'inizio del periodo). Se la scrittura del modo fallisce dopo piu' di un secondo, per 10 minuti non si riprova (ne' `X` ne' la copia A=B): solo la prima trasmissione paga l'attesa. Prova in `hamlib_rig.rs`, finto rigctld con ritardo su `X`.
- Windows: le finestre a parte (Impostazioni comprese) si mostrano a pagina caricata e non subito: prima, cliccando «Impostazioni», si vedeva un lampo vuoto prima del contenuto. Rete di sicurezza: dopo 4 secondi si mostrano comunque. Non provato in onda sul PC.
- Lista dei desiderati: nuova opzione «Dai messaggi: solo CQ e 73» (spenta di fabbrica), avvisa solo quando la stazione chiama CQ o manda 73/RR73/RRR; e nella pillola gialla DX un pulsante ◉ che mette il DX attuale nella lista e accende gli avvisi (richiesta di #161). Spenti di fabbrica per le opzioni; il pulsante agisce solo al clic.
- JTTY: i pulsanti Run / S&P / Chat non stanno piu' sopra le macro; si scelgono dal menu Modo (con il loro suggerimento), accanto al prefisso Chat e al clic sulle etichette.
- Display della radio: SPLIT acceso compare sotto TUNE; un clic spegne lo split della radio.
- Etichetta gialla del DX: niente bordo celeste al passaggio del mouse. Bande aperte, «Le più lontane»: colonna del paese piu' a sinistra e carattere piu' piccolo.

## 0.11.399 - 2026-12-05

- Bande aperte, «Le più lontane che mi ascoltano»: il nome del paese si sposta di 15 punti a sinistra (la colonna del nominativo si stringe).
- **Contest EME Q65: Cabrillo dal log ADIF** (come WSJT-X 3.3.0 beta 11): nuovo modulo `core/crates/contest/src/eme_cabrillo.rs` (lettura ADIF per lunghezza in byte, bande e modi Cabrillo, locatori a 4 caratteri, giorni del contest e fine settimana, fusione di piu' log, 100 punti a QSO, moltiplicatori per locatore e banda). I QSO ripetuti restano nel log ma valgono zero punti; i QSO senza locatore restano (il rapporto ricevuto prende il posto del locatore) e fanno punti senza moltiplicatore. Nove prove sulle attese di WSJT-X.
- «Bande aperte» / chi mi ha ricevuto (PSK Reporter): il flusso in tempo reale passa di fabbrica su una connessione cifrata (TLS, porta 1884, certificato verificato; interruttore «Collegamento cifrato (TLS)» in Impostazioni › Servizi online, spento usa la porta 1883 in chiaro); ogni riga ha la colonna dell'azimut dal tuo locatore; se il server non manda piu' nulla, nemmeno la risposta al ping, entro 90 s il collegamento si rifa da solo; sotto l'elenco il credito a PSK Reporter con il link a pskreporter.info. Testi in tutte le lingue (nl e ru con gli script). Provato contro il broker vero (con e senza TLS) e con le prove automatiche; la grafica non e' stata guardata a schermo nei due temi.
- TCI allineato a WSJT-X 3.3.0 beta 11 (#118): l'attesa della conferma dello split vale solo per una segnalazione nuova del server e, se Aurora ha ancora in giro un comando opposto, lo split si richiede anche quando l'ultimo stato letto sembra gia' giusto; un collegamento che cade durante la preparazione dello split da' un errore chiaro; alla chiusura lo split si spegne con e senza il numero del ricevitore. Audio, periodo e tono di trasmissione non sono mai rifiutati con il quadrante fuori banda (nessun controllo di banda in `tci.rs`, prova aggiunta). Il modo di ricezione confermato resta tale durante il PTT (Aurora non scrive il modo in trasmissione). Provato con il server TCI finto, non con una SDR.
- WSPR allineato a WSJT-X 3.3.0 beta 11: l'OSD, dopo un pivot mancante (colonne piu' sicure dipendenti), non usa piu' la scorciatoia valida solo in forma sistematica e calcola la distanza di ogni candidato per intero (prima poteva scegliere una parola sbagliata o riportare una distanza falsa); nella terza passata il recupero dei segnali deboli ha una quinta prova, la verosimiglianza locale nel fading (7 simboli, nucleo di correlazione del canale), dopo i blocchi da 1, 2, 3 simboli e la metrica normalizzata; la normalizzazione dei simboli con varianza nulla restituisce simboli neutri. FST4W gia' allineato (OSD veloce invariato in beta 11); limiti di ricerca fissi fra le passate gia' come nel riferimento (Aurora non ha l'errore di calibrazione del quadrante). Provato con prove automatiche (distanza esatta dopo il pivot mancante, fading contro calcolo diretto), non confrontato con le decodifiche di WSJT-X su file reali.
- Nuovo modo JTTY (WSJT-X 3.3.0, beta 8-11), tastiera a tastiera in 4-GFSK a 31,25 baud con trame da 1,888 s: nel crate `jt` (modulo `jtty`) atomi di 34 bit, impacchettatore del testo (meno trame possibili), CRC-12, codice tail-biting, onda e ricevitore (sincronismo, correlazioni, decodifica a lista, ricomposizione dei messaggi), provato sul file di esempio di WSJT-X; in `mode-digi` il modo `jtty` con ricevitore e trasmettitore a flusso (frequenza = tono piu' basso, ±50 Hz di ricerca, ora UTC a inizio riga); nell'app tra i Digimodi: pulsanti Run / S&P / Chat con le macro F1-F8, prefisso «MYCALL: » in Chat (una volta per giro), etichette dei nominativi sulla cascata (CQ e «CALL:», priorita' Me > Cq > altri, 60 s) con clic che imposta DX Call e, a scelta, la frequenza Tx; Guida, crediti e traduzioni (nl e ru dagli script). Da provare in onda con WSJT-X 3.3.0; il ricevitore e' semplificato (manca la scala di decodifica a 1/2/4 simboli e la sottrazione). Analisi in `docs/analisi-jtty.md`.
- Riquadro Trasmissione: con Hound acceso, STOP TX e i puntini, il «×» accanto al DX giallo non va piu' a capo (creava un secondo rigo); l'etichetta si stringe invece di spingerlo sotto.

## 0.11.398 - 2026-12-04

- Riquadro Trasmissione: niente piu' contorno celeste attorno al DX giallo dopo averci cliccato (il focus tornava sul pulsante dopo Invio o Esc).
- Telefono: la pagina compatta non viene piu' rimpicciolita al 65% dalla dimensione automatica dell'interfaccia (valeva sotto i 1100 punti, quindi anche sul telefono: tutto diventava minuscolo come una versione per PC); Attivita' di banda mostra al massimo 5 righe in vista (le altre si scorrono col dito); la frequenza in alto non finisce piu' sotto la pillola RX/TX e, a 360 punti, il contatore del periodo non copre il pulsante Aggiorna.
- Linux: le Impostazioni aperte dalle pagine (SSTV, Digimodi, Satelliti, interruttore Auto) si aprono come riquadro dentro la finestra principale e non come finestra a parte senza cornice, dove il piede con Salva restava fuori dalla finestra e alla chiusura (X) restava una schermata vuota (#144). Windows non cambia.
- Olivia e Contestia: il testo ricevuto non va piu' a capo a ogni blocco (colonna di 2-4 caratteri nella finestra RX dei Digimodi, #160). Il ricevitore consegna un blocco ogni 1-8 s e la pausa per andare a capo da soli era 1,5 s; per questi due modi ora e' 10 s.

## 0.11.397 - 2026-12-04

- Memoria che cresceva senza fine (circa 10 MB al minuto, decine di GB in un giorno) su un PC con 2 processori e ingresso a 44,1 kHz: le code dell'audio d'ingresso verso la cascata e verso SSTV, WEFAX, modi testuali e motore hanno ora un tetto; se chi legge resta indietro si buttano blocchi con un avviso nel registro che dice quale tratto e' fermo.

## 0.11.396 - 2026-12-04

- Cascata dei modi digitali: la rotella del mouse sulla cascata cambia lo zoom di un passo (×1 ↔ ×2 ↔ ×4, senza girare in tondo e senza far scorrere la pagina); lo zoom col menu c'era gia' dalla 0.11.382 (#139). `stepZoom` in `lib/wfZoom.ts`, prova nuova; suggerimento e Guida aggiornati in tutte le lingue.
- Scheda EME (Moon Tracking): nella scheda Luna ora anche le coordinate della Luna (geocentriche RA, DEC, GHA e topocentriche RA, DEC, LHA), la sequenza RX/TX con timer sul ciclo di due minuti (Est trasmette nel primo minuto, Ovest nel secondo, scelta automatica dalla longitudine del DX o a mano) e, con il locatore del DX, il suo sorgere e tramonto della Luna, il Doppler reciproco e l'offset di polarizzazione spaziale. Solo lettura: la radio non viene toccata.

## 0.11.395 - 2026-12-04
- Finestra Impostazioni separata (Linux): la riga centrale non spinge piu' fuori dalla finestra il piede con Salva; pulsante Impostazioni della pagina SSTV staccato dalle schede e con bordo leggibile (#144).
- Il riquadro del nominativo (passando il mouse nelle liste) resta visibile 1,5 s dopo che il mouse esce dalla riga, invece di sparire subito: negli elenchi che scorrono non si faceva in tempo a leggerlo (#157).
- Livello dell'audio in ingresso: dopo un errore di lettura il cursore e AUTO si riprovano ogni 30 s, invece di sparire fino al riavvio (#156).
- Satelliti: AO-91 (ripetitore FM 145,960/435,250 MHz, tono 67 Hz) nell'elenco integrato, non serve piu' scriverlo in `satelliti-utente.json` (#155).
- Satelliti: la correzione Doppler funziona anche con la radio collegata tramite Cat4OM (ricezione sempre; trasmissione sul secondo VFO se la radio dichiara split o un secondo VFO scrivibile), con Hamlib nulla cambia (#155).

## 0.11.394 - 2026-12-03

- Impostazioni: il riquadro si dimensiona in percentuale dello schermo e non esce piu' dal bordo su Linux, il pulsante Salva resta sempre visibile (#144).
- «Un solo clic: rispondi alla stazione» (Impostazioni › Modi › FT8 · FT4 › Schermo, spento di fabbrica): per chi non riesce a fare il doppio clic (#154).
- Mappa DX: opzione «Puntini piccoli» (spenta di fabbrica) per non coprire i quadrati della griglia (#153).
- SSTV: il pulsante delle Impostazioni accanto a «Componi e trasmetti» ora ha la scritta e il bordo in tinta (#144).

## 0.11.393 - 2026-12-03

- SSTV: tono di accesso al ripetitore (#144). Nuova opzione in Impostazioni › SSTV › Trasmissione › Ripetitore, spenta di fabbrica: frequenza 300-3000 Hz (di fabbrica 1750) e durata 0,5-10 s (di fabbrica 3). Con l'opzione accesa la pagina SSTV mostra accanto a «Trasmetti» i pulsanti «Tono + immagine» (tono, 0,1 s di silenzio, poi l'immagine con intestazione e VIS completi) e «Solo tono». Il tono e' una sinusoide allo stesso livello dell'immagine con salita e discesa di 15 ms (niente click), passa dalla stessa catena di trasmissione (PTT, tempo massimo, Stop/Esc) e parte solo da quei pulsanti: F1 e le macro restano senza tono. API: `POST /sstv/tx?...&tone=true` e `POST /sstv/tx/tone`.

## 0.11.392 - 2026-12-03

- Lettura dell'altro VFO (con «Leggi anche gli altri dati della radio»): con la radio sul VFO B si legge il VFO A, non piu' di nuovo il B. Dopo la lettura Aurora riporta la radio sul VFO di prima solo se l'ha spostata la lettura stessa: un tasto A/B premuto sulla radio in quel momento non viene piu' annullato.
- Kenwood TS-570D/TS-570S con Hamlib: il passaggio da VFO A a VFO B (e ritorno) fatto sulla radio ora si vede in Aurora (#151). Hamlib legge la frequenza del VFO che crede in uso e lo riallinea solo quando gli si chiede il VFO: prima di ogni lettura della frequenza Aurora chiede il VFO in uso (`v`, sola lettura con `IF;`), senza mai cambiarlo. Gli altri modelli non cambiano.
- SSTV: nell'elenco delle frequenze compaiono anche quelle della ISS per gli eventi SSTV, 145.800 MHz (2 m) e 437.550 MHz (70 cm), accanto a quelle di chiamata gia' presenti (#144). La radio va messa in FM a mano.
- Attivita' di banda: con un ordine per colonna diverso dall'ora (paese, dB, Hz, messaggio) non si disegnano piu' le intestazioni di periodo, che comparivano a ogni riga con le ore mescolate (#150). Con l'ordine di arrivo o per ora restano.
- Attivita' di banda: quando la lista e' ordinata per una colonna, sopra i titoli compare sempre un pulsante «Ordine: Paese ▲ ✕» che con un clic rimette l'ordine di arrivo (#150). Prima la freccia stava solo sul titolo, che in una finestra stretta poteva restare fuori vista; il suggerimento ricorda che con un ordine per colonna «piu' recente in fondo» non vale.
- Linux: trascinare un'immagine dal Desktop sulla finestra non chiude piu' il programma (#144). Lo spegnimento del gestore dei file trascinati di Tauri, messo nella 0.11.388 per Windows, ora vale solo su Windows.

## 0.11.391 - 2026-12-03

- Pagina Stazione con schede staccate o nascoste e «Sposta e ridimensiona le finestre» acceso (#147): la scheda ridimensionata o spostata non torna piu' com'era al rilascio (le misure si salvavano nella disposizione di sempre invece che in quella mostrata).
- CAT «Nessuno» (radio senza CAT, #149): l'avviso sul PTT con RTS/DTR non e' piu' in grigio e, dopo il clic su «Imposta solo PTT (Hamlib · Dummy)», dice cosa scegliere ora (porta COM e RTS o DTR nel riquadro PTT).
- Effetti di Natale spenti per tutti: neve e luci a filo partono spente anche per chi aveva salvato una scelta con le versioni precedenti (chiave di archivio nuova); chi li vuole li riaccende in Impostazioni › Aspetto › Effetti a tema.

## 0.11.390 - 2026-12-02

- Effetti di Natale: tutti ripartono con neve e luci spente. La scelta salvata dalle versioni prima della 0.11.388 (anche «Automatico» o «Acceso» provati per curiosita') non vale piu' (chiave nuova `aurora-theme-effects-v2`); chi li vuole li riaccende in Impostazioni › Aspetto › Effetti a tema.
- Librerie aggiornate alle ultime versioni minori: interfaccia (`vite` 8.4.1, `@vitejs/plugin-react` 6.3.1, `@testing-library/user-event` 14.6.14), servizio dei rapporti (`wrangler` 4.170.0, tipi di Cloudflare) e crate di Rust (`rustls` 0.23.47, `http` 1.6, `mdns-sd` 0.22.1, `byteorder`, `pin-project-lite`; nel programma desktop anche `jiff`). Nessun cambio di comportamento.
- Attivita' di banda, richiesta di Luc (#148): nuovo pulsante «Pausa filtri» nella barra del titolo, accanto a «Filtro» (compare solo se c'e' almeno un filtro attivo): la lista mostra tutto per un momento senza toccare i filtri impostati; premendo «Riattiva filtri» il tuo filtro torna. In pausa «Filtro» diventa tratteggiato con ⏸. Vale solo per la lista (le Automazioni usano sempre i filtri veri), non si salva e a ogni avvio i filtri sono attivi; qualunque cambio dei filtri la termina. Nel pannello del filtro, in fondo, due preset («Preset 1» e «Preset 2»): «Salva qui» registra i filtri di adesso, un clic sul nome li riapplica (posto vuoto spento); si ricordano per dispositivo. Testi in otto lingue e Guida.
- Pagina Stazione, seguito di #147: la Cascata e le altre schede ora si alzano e si abbassano. Tra due schede una sopra l'altra (Cascata sotto Attivita' di banda e Log, Trasmissione e CQ sotto Cluster e Comandi, Comandi sotto Bande aperte) compare una maniglia orizzontale: trascinandola una scheda cresce e quella accanto cede spazio (minimo 3 righe), a quarti di riga; prima, con la pagina bloccata, non c'era nessun modo di cambiare l'altezza. La Trasmissione non si compatta piu' a gradini: righe dei messaggi, file di pulsanti e intestazione del DX si adattano con continuita' all'altezza vera della scheda (da 17 a 28 px per riga), senza il vuoto in fondo e senza scorrere dentro la scheda finche' c'e' lo spazio per il minimo. La rotellina sopra una scheda non fa piu' scorrere tutta la pagina: la pagina a blocchi non scorre piu' (solo con le righe al minimo, finestra molto bassa) e, se una disposizione salvata arriva piu' in basso delle 24 righe, le righe si stringono per farla combaciare con la finestra.
- Pagina Stazione con schede nascoste o staccate, seguito di #147: le maniglie di ridimensionamento ora compaiono sempre tra due schede vicine anche quando, dopo averne nascoste alcune, i bordi non coincidono piu' con quelli di partenza (bordi entro un quarto di riga o colonna, schede sovrapposte solo in parte) e si fermano al limite (minimo di ogni scheda e schede vicine) invece di sparire. Nascondendo schede che formano insieme un rettangolo (per esempio Attivita' di banda e Log, oppure Trasmissione e CQ) le altre riempiono tutto il posto libero, senza buchi.

## 0.11.389 - 2026-12-02

- Nuova opzione «Mostra tutti i messaggi della stazione in QSO» (#146), spenta di fabbrica, in Impostazioni › Aspetto e avvisi › Evidenziazioni e colori › «Aspetto dei messaggi»: come in WSJT-X, durante un QSO tutte le righe della stazione e tutte le mie trasmissioni restano in lista, riga per riga, in Attivita' di banda e nella Finestra RX (qui anche i messaggi della stazione fuori dalla finestra di frequenza), senza la riga ferma in cima; l'evidenziazione gialla (e il cambio di colore a ogni risposta) va sulla riga piu' recente della stazione, dove si trova, e le trasmissioni uguali di fila del QSO non si raggruppano in «×N». Spenta resta la vista di sempre. Prove nuove (`DecodeList.test.tsx`, `rxWindowRows.test.ts`), Guida e testi in tutte le lingue.
- Pagina Stazione con lo schermo basso (1920x1080 con la barra di Windows, #147): la Trasmissione non scorre piu' dentro la scheda con la rotellina e la Cascata non taglia piu' la scala delle frequenze. Il contenuto si compatta a gradini in base all'altezza vera della scheda (messaggi, pulsanti QSO e riga del DX piu' bassi; barra della cascata su una riga) e vale anche per le disposizioni gia' salvate; la disposizione di partenza da' piu' righe a Trasmissione e Cascata. Prova nuova.
- Menu «RADIO» di CAT4OM: si apre sotto il pulsante anche con la scala dell'interfaccia diversa da 100 %.

## 0.11.388 - 2026-12-02

- Menu «RADIO» di CAT4OM: la tendina si apre sotto il pulsante anche con la scala dell'interfaccia diversa da 100 % (le coordinate dell'elemento fisso non tenevano conto dello zoom della pagina e il menu compariva spostato a sinistra). Prova nuova.
- SSTV: le righe senza sincronismo vengono ricostruite seguendo il ritmo di riga invece di restare nere (#145). Quando un impulso di sincronismo e' coperto da evanescenza o da un disturbo, anche per piu' righe di fila, la riga si legge dove la mette il ritmo dei sincronismi buoni (con la deriva dell'orologio misurata); la percentuale «Sync» conta solo gli impulsi trovati davvero, il silenzio di un'interruzione resta nero e il solo rumore non apre immagini.

- «Non decodificare con la radio scollegata» (spenta di fabbrica, Impostazioni › Modi › FT8 · FT4 › Decodifica): con la radio spenta ma la sua scheda audio ancora accesa il rumore dava ogni tanto un falso messaggio. Accesa, con un CAT configurato e scollegato da almeno due periodi, il motore proprio non decodifica i periodi (FT8, FT4, JT65, JT9, Q65, MSK144, FST4, WSPR) e Attivita' di banda mostra «Radio non collegata: decodifica ferma»; alla riconnessione riparte subito. Trasmissione, sequenza e cascata non cambiano; con CAT «Nessuna» non fa nulla. Tooltip e Guida nelle sei lingue piu' olandese e russo.

- Installatore: con meno di 300 MB liberi sul disco di destinazione si ferma prima di copiare o rinominare qualsiasi file (pacchetti 4078208A e 660FB40A: con 129 e 149 MB liberi la copia restava ferma per decine di minuti e il programma vecchio era gia' stato tolto). Con le finestre spiega quanto spazio c'e', quanto ne serve e che la versione installata non e' stata toccata, con Riprova e Annulla (otto lingue); in modo silenzioso (aggiornamento da Aurora) esce con codice 2, lo scrive in `installazione.log` e manda il rapporto anonimo con causa «spazio». Tra 300 e 500 MB resta solo l'avviso nel registro.

- SSTV: trascinare un'immagine dal Desktop sulla finestra di trasmissione ora funziona su Windows (Tauri sostituiva il gestore dei file trascinati di WebView2 e la pagina non riceveva l'evento `drop`; il copia e incolla gia' funzionava): `disable_drag_drop_handler` sulla finestra principale e sulle finestre staccate (#144).
- Cambio radio con un clic per CAT4OM (#142): con il collegamento CAT4OM e almeno due radio nel gruppo (per esempio un TS-990 per le onde corte e un TS-2000 per VHF e satelliti) a sinistra del display, dove con OmniRig c'e' il blocchetto RIG 1 / RIG 2, compare il menu «RADIO» con i nomi delle radio e quella in uso evidenziata; la scelta imposta solo la radio comandata (`cat4om_radio`), senza scrivere frequenza, modo o potenza. Le radio usate da un altro programma o non collegate si vedono con una nota senza bloccare le altre. L'elenco si chiede a CAT4OM all'apertura del menu e al massimo ogni 45 s; con una sola radio, senza CAT4OM o sul telefono il menu non c'e'; durante la trasmissione e' disattivato (tooltip col motivo) e il cambio non avviene mai da solo. Colori dello stile del display, testi in tutte le lingue, Guida (sezione Radio). Provato solo con prove automatiche, non con radio vere.
- Effetti di Natale spenti di fabbrica: neve e luci a filo partono su «Spento» (prima la neve era su «Automatico» dal 1° dicembre al 6 gennaio); chi li vuole li accende in Impostazioni › Aspetto › Effetti a tema. Tooltip e Guida nelle sei lingue piu' olandese e russo.
- Rapporti e assistenza, niente piu' «a chi ti aiuta»: i testi dei Rapporti (codice dopo l'invio del pacchetto, finestra dopo un crash, versione nella scheda Informazioni, log dell'agente, Guida) dicono di scrivere il codice o la versione nella segnalazione su GitHub, non di darli a una persona; tutte le lingue.
- Assistenza solo da GitHub, non per email: nella scheda Assistenza delle Impostazioni spariscono il campo «Email per l'assistenza» e il pulsante «Manda per email» (e la preferenza `supportEmail`); in cima al riquadro due passi chiari (1: «Prepara il pacchetto per l'assistenza», 2: apri una segnalazione su GitHub e trascina lo zip nel messaggio, alle email non si risponde) e il nuovo pulsante «Apri una segnalazione su GitHub», che c'e' anche quando il pacchetto non si puo' preparare (telefono), con la nota di non mandare pacchetti per email. Guida (sezione «Chiedere assistenza (solo su GitHub)», pagine di Impostazioni, Problemi comuni) e traduzioni olandese e russa riscritte di conseguenza.
- SSTV, «Rispondi con la sua foto» (#144): nel visore di un'immagine ricevuta un pulsante nuovo apre il compositore con la foto ricevuta come riquadro con cornice grigia sopra l'immagine da trasmettere (in basso a destra, circa un quarto della larghezza), cosi' l'altra stazione vede come la ricevi; il riquadro e' un livello «Foto ricevuta»: si sposta trascinandolo, si ingrandisce e rimpicciolisce con il pallino d'angolo senza deformarlo (o con il cursore Larghezza), si ruota, si regola la cornice (spessore e colore) e si toglie dall'elenco dei livelli; «+ Foto ricevuta» nella scheda Livelli lo rimette con l'ultima immagine arrivata (uno solo alla volta). Entra nell'immagine davvero trasmessa e nell'anteprima; non si salva nei modelli (dipende dall'ultima immagine ricevuta). Il «Rispondi» di prima resta com'e'. Testi in sei lingue piu' olandese e russo, Guida e prove (`app/src/lib/sstv.ts`, `sstvRender.ts`, `components/sstv/Composer.tsx`, `History.tsx`, `pages/SstvPage.tsx`)

## 0.11.387 - 2026-12-02

- Falsi «blocco del programma» con il PC in sospensione, lo schermo bloccato o un altro programma davanti: il controllo guarda anche la finestra in primo piano di Windows, oltre all'ultimo evento di fuoco, che dopo ore restava quello vecchio e faceva segnalare blocchi che finivano da soli.
- Invio a HRDLOG.NET: il server risponde in tempi molto diversi (da 0,5 a quasi 30 secondi) e con l'attesa di 20 secondi molti invii scadevano e restavano in coda; ora Aurora aspetta fino a 45 secondi. Un errore di connessione dice cosa e' successo (connessione chiusa o interrotta dal server, rifiutata, tempo scaduto) invece del solo «server non raggiungibile»; vale anche per eQSL e per gli altri invii diretti.
- Tinta piena delle righe: la riga fissa del QSO in corso (la stazione che sto chiamando: gialla chiara, arancio, verde o azzurra secondo la sua ultima risposta, con il colore proprio) non ha piu' l'etichetta trasparente con il testo bianco, illeggibile sul suo sfondo chiaro; li' l'etichetta resta una pillola piena con il suo colore (per esempio il viola del nuovo DXCC banda) e il testo a contrasto, in tema chiaro e scuro. Il messaggio che nomina il DX torna a prendere la tinta del suo tipo (il contorno giallo e' solo un contorno).
- Etichette delle liste (Attivita' di banda, CQ, decodifiche): niente piu' alone luminoso intorno alla pillola, colore piatto, cosi' non sfuma verso i bordi della colonna.
- Attivita' di banda e CQ: il testo dell'etichetta (NUOVA STAZ., STAZ. BANDA, GIA' LAVORATO...) e' allineato a sinistra nella colonna Etichetta, non piu' al centro.
- Rotore: quando `rotctld` si ferma perche' la porta seriale non si apre, l'errore (scheda Rotore e Impostazioni) dice in chiaro che la porta e' occupata da un altro programma o non esiste, con il nome del programma se e' uno noto (OscarWatch, PSTRotator, rotctld...), e il testo di Hamlib resta tra parentesi; se la porta e' la stessa della radio lo dice. Il registro dei comandi del rotore non taglia piu' a 140 caratteri il motivo dell'uscita di `rotctld` (fino a 1500 caratteri, ultime 20 righe di stderr, prima le righe che parlano di apertura e porta). Dopo cinque aperture non riuscite di fila con lo stesso errore si riprova ogni 30 s invece che ogni 5 s (si torna a 5 s alla prima riuscita o cambiando le impostazioni del rotore). Nell'elenco dei modelli il GS-232B e' segnato «consigliato per ERC/ERC-M» (controller DF9GR in USB), con tooltip e paragrafo nella Guida, in tutte le lingue.

- Carta politica chiara con la linea grigia: la notte e' disegnata con i colori della carta scura invece di velare di scuro i pastelli, che diventavano macchie oliva e fango (Alaska, Groenlandia, Australia) accanto a un giorno quasi bianco; la velatura resta piu' leggera per i crepuscoli e i nomi dei paesi di notte sono chiari.
- Mappa DX: quadrati lavorati, stazioni, linee, propagazione, casa, Sole e Luna ripetuti anche nelle copie del mondo ai lati (prima la nuvola dei quadrati finiva di netto sul meridiano 180 e le copie laterali restavano vuote); la riga gialla della linea grigia solo sul terminatore (prima correva anche lungo la chiusura del poligono al polo e a ±540°); sulla carta politica chiara i quadrati hanno un bordo dello stesso colore scurito e un riempimento piu' leggero, cosi' si leggono anche di giorno sui paesi pastello e i paesi tengono il colore.

- Neve a tema nell'intestazione piu' visibile: fiocchi da 4 a 9 px, piu' opachi, grigio-azzurro piu' scuro sul tema chiaro; il numero cresce con la larghezza della barra (uno ogni 25 px circa, da 30 a 120) e la caduta copre l'altezza reale della barra. Regole di accensione invariate.

## 0.11.386 - 2026-12-01

- Info: la scheda «Codice derivato» (i crediti del codice derivato da altri programmi) e' chiusa di fabbrica e si apre con un clic sul titolo.
- Modi testuali, tasto «Auto»: la pausa prima di tornare in ricezione si sceglie in «Pausa prima di tornare in ricezione (Auto)» (Impostazioni del modo e Impostazioni › Modi › PSK · RTTY · CW › Ricezione e trasmissione): 0,3 - 0,5 - 0,8 - 1,0 - 1,5 - 2,0 - 3,0 s, di fabbrica 1,5 s (chi non la tocca non cambia niente). Piu' corta = ritorno in RX piu' pronto, ma se si scrive piano il PTT puo' scattare fra una parola e l'altra; il tempo che il motore impiega a finire il testo in coda e a mandare la coda del modo non cambia. Valore solo di questo PC (non dal telefono), ricordato fra gli avvii, limitato fra 0,3 e 3 s. Regole di apertura e chiusura di Auto invariate. Guida e suggerimento del tasto aggiornati nelle otto lingue; prove automatiche.

## 0.11.385 - 2026-12-01

- Mappe: niente piu' fasce e righe orizzontali da un bordo all'altro (la Cukotka russa verso 65-70° N, le Figi verso 17° S, l'Antartide). I paesi che attraversano il meridiano di 180° si disegnano ora interi da entrambi i lati, nella carta politica chiara e scura e nella terra disegnata dal programma sotto le altre mappe (Mappa DX e mappa di Live).
- Scheda Luna: il calendario del mese e' un vero calendario in una finestra a parte (pulsante «Calendario del mese»): griglia da lunedi' a domenica con i nomi dei giorni nella lingua dell'interfaccia, per ogni giorno sorgere e tramonto (UTC) ed elevazione massima della Luna; sfondo piu' marcato nei giorni con la Luna alta (da 30°, i buoni per l'EME) e piu' tenue con la Luna bassa (sotto 10°), oggi evidenziato, frecce per cambiare mese, «Oggi», Esc o X per chiudere. La scheda resta piccola; si adatta anche al telefono. Guida aggiornata in tutte le lingue.
- Riquadro Trasmissione: DX scritto a mano. Un clic sull'etichetta DX (o sul «—») apre nominativo e locatore (4 o 6 caratteri); Invio li manda al motore e i messaggi Tx1-Tx6 si ricompongono da soli, Esc annulla, gli errori (nominativo o locatore non validi) si leggono sotto i campi; il «×» toglie il DX come «Canc DX». Non parte nessuna trasmissione: Abilita Tx resta a te. Serve per chiamare una stazione non decodificata (per esempio in EME); vale in tutti i modi con il riquadro Trasmissione, non sul telefono. Nuovo paragrafo della Guida «Chiamare un DX a mano: nominativo e locatore» in tutte le lingue.
- Pagina Contest: nuova attivita' «EME – Q65 Pileup – Q65-60A» (spenta finche' non la scegli), come la «Q65 Pileup» di WSJT-X: Tx2 `DX TU LOC`, Tx3 `DX TU R LOC`, Tx4 `RRR`, Tx5 `73`, CQ senza parola di gara, Tx1 non usato; al solo locatore del DX si risponde con «R + locatore», all'«R + locatore» con RRR, al suo RRR con 73. All'attivazione passa a Q65-60A e trasmette solo in Q65; a fine QSO la trasmissione si ferma come nei QSO normali (niente CQ automatico come nelle gare). I QSO vanno nel log con PROP_MODE=EME e nel log dell'attivita' da qualunque pagina partano; doppio solo sulla stessa banda; l'ADIF dell'attivita' ha PROP_MODE=EME e niente CONTEST_ID. Nuova voce «Q65 Pileup (EME)» nella tendina dei messaggi del contest e paragrafo nella Guida in tutte le lingue.
- Scheda Luna (Satelliti): piu' piccola e ordinata; il cambio «Satelliti | Luna» e' un controllo segmentato nella barra del titolo (non si schiaccia piu' nella scheda); dati di Luna e Sole a coppie etichetta/valore che vanno a capo con la larghezza; calendario dal pulsante piccolo accanto alla frequenza; «Pulisci» e «Metti a log» piccoli, affiancati, a destra; solo colori del tema.
- Log EME: il menu del modo mostra solo i modi da EME (Q65, JT65, MSK144, JT4, CW, SSB), riparte dall'ultimo scelto (di fabbrica Q65); la propagazione resta EME.
- Pagina VHF · EME · Meteor: pulsante «Luna» nella barra di «CQ e novita'» (solo gruppo VHF, spento di fabbrica, ricordato) che mostra la scheda Luna nella parte alta del posto della coda; il modo del log e' quello in uso. Il rotore resta nella pagina Satelliti; nulla cambia sul telefono.
- Rotore con porta seriale avviato da Aurora: attesa di 2 s dopo l'avvio di rotctld prima della prima lettura (alcuni controller si riavviano all'apertura della porta); se la posizione non arriva mai dopo il collegamento la scheda Rotore e le Impostazioni dicono cosa controllare; il pacchetto di assistenza contiene `diagnostica/rotore-comandi.log` (righe scambiate con rotctld, stessi limiti della traccia della radio).

## 0.11.384 - 2026-12-01

- Satelliti, scheda Rotore: la Luna per il locatore della stazione (azimut, elevazione, distanza, sorgere e tramonto in UTC), «Punta alla Luna» (un solo comando al rotore) e «Segui la Luna» (spento a ogni avvio; ricalcola ogni 5 s e muove il rotore solo oltre mezzo grado). Con la Luna sotto l'orizzonte il rotore non si muove.
- Satelliti: la scheda dell'elenco puo' mostrare la Luna al suo posto (pulsanti «Satelliti | Luna», scelta ricordata, di fabbrica l'elenco): Luna e Sole, distanza, perdita del percorso EME, diametro apparente, Doppler della propria eco alla frequenza scelta (solo da leggere, la radio non si tocca), sorgere e tramonto, log del QSO EME (modo da menu, frequenza e ora modificabili, Luna e Doppler verso il DX dal suo locatore; nel log con PROP_MODE=EME) e calendario del mese.
- Rapporti di «blocco del programma»: al risveglio del PC dalla sospensione non si scrive piu' un falso blocco (battito del runtime fermo con la finestra in secondo piano); quando il blocco e' vero, il rapporto dice se e' fermo tutto il motore o un solo thread.
- Pannello Log: mentre una riga lampeggia il pannello non si ridisegna piu' quattro volte al secondo se la riga non si e' mossa.
- Pagine senza cascata (Log, Mappa, Statistiche, Satelliti...): le righe dello spettro che arrivano dal motore non si elaborano piu', meno lavoro per il PC.
- Registrazione dei QSO (log di Aurora, QSO ricevuti da altri programmi, log del contest) fuori dai thread del motore: un'importazione o un'esportazione lunga del log non puo' piu' fermare il resto del programma mentre si salva un QSO; anche l'analisi e le correzioni del log del contest leggono e scrivono il disco a parte.

- Attivita' di banda: con «piu' recente in fondo» acceso e un ordine per colonna scelto la lista non salta piu' in fondo a ogni periodo; l'ordine scelto parte dall'alto, dove restano la riga del QSO e la coda.
- Rotore: se si comanda un'elevazione (satelliti) e dopo 45 secondi quella letta non si e' mossa, la scheda Rotore e la pagina Impostazioni del rotore avvisano che il controller segue l'azimut ma non risponde all'elevazione e di controllare modello scelto, velocita' ed elevazione abilitata nel controller (caso di un controller ERC senza elevazione).
- DX Cluster: se tutti i cluster telnet sono fuori uso, la riserva dal web parte dopo 30 secondi invece di 90 (e il controllo gira ogni 5 secondi invece di 15), cosi' la lista degli spot si riempie prima.
- CAT con «Hamlib NET rigctl»: l'errore «rigctld ha chiuso il collegamento» ora dice che quel modello non avvia nessuna radio e serve un `rigctld` gia' in funzione sulla porta scelta (o il modello della radio con porta COM e velocita' giuste), invece del generico «la radio non risponde» (#135).
- «Trasmissione ferma»: la notifica in alto si vede anche con le notifiche informative spente nelle preferenze (prima, spente quelle, non compariva piu' nessun avviso dell'arresto).
- Effetto neve del tema: i fiocchi cadono su tutta la barra in alto e non piu' solo su una parte; tolto il velo sulle lettere del nome «AURORA», che le rovinava. Guida nelle sei lingue piu' olandese e russo.
- Librerie del programma Windows aggiornate (zbus 6.6, windows-sys 0.101).

## 0.11.383 - 2026-11-30

- Mappa DX e altre mappe: nuovi sfondi «Carta politica» e «Carta politica (scura)» (richiesta di N6SPP), scelti dal menu degli sfondi di giorno e di notte; di fabbrica restano Blue Marble e City Lights. Disegnata dal programma con i dati di Natural Earth (dominio pubblico), senza servizi di tessere di terzi e anche senza internet: paesi con colori pastello diversi tra vicini, confini e coste nitidi, nomi dei paesi in inglese da zoom 3, dati a 1:50 milioni e, da zoom 5, a 1:10 milioni.
- Impostazioni › Aspetto e avvisi › Evidenziazioni e colori: la tavolozza dei colori non ha piu' lag. Prima ogni minimo spostamento nel selettore salvava i colori, rifaceva l'intera pagina e avvisava tutta l'interfaccia; ora mentre si trascina cambiano solo il selettore, il suo campione e le due variabili CSS del colore (al massimo una volta per disegno dello schermo), e il salvataggio e' uno solo, alla chiusura del selettore.
- Nuova opzione «Colora tutta la riga (come WSJT-X)» (Impostazioni › Aspetto e avvisi › Evidenziazioni e colori), spenta di fabbrica: la riga di una decodifica con un'evidenziazione prende, in tinta piu' morbida, il colore scelto per il suo tipo; l'etichetta e il bordo restano al colore pieno. Non copre i colori con la precedenza (il mio nominativo con sfondo diverso, i colori chiesti da un programma collegato, la riga scelta).
- Propagazione: il valore Bz (campo magnetico interplanetario, in nT) accanto al vento solare nei riquadri dei dati solari (richiesta di N6SPP). Il dato c'era gia' nel feed, ora si vede.
- Pannello Log: colonne facoltative Commento, Nome, QTH e Locatore, nascoste di fabbrica; si accendono dal menu del tasto destro sui titoli e la scelta si ricorda su ogni dispositivo (richiesta di N6SPP).
- Rotore: una lettura della posizione non riuscita ogni tanto (timeout o `RPRT` di un controller lento, per esempio un ERC di azimut ed elevazione) non fa piu' cadere e rilanciare `rotctld`. Si tollerano fino a cinque errori di fila con le letture che rallentano fino a 3 s; connessione chiusa o `rotctld` fermo cadono subito. Le risposte arrivate in ritardo si scartano, cosi' il comando di posizione arriva anche durante gli intoppi; l'ultimo errore si vede nella scheda del rotore e nelle Impostazioni anche da collegato. Guida nelle sei lingue piu' olandese e russo; prove automatiche.
- «Tinta piena (come WSJT-X)» (Impostazioni › Aspetto e avvisi › Evidenziazioni e colori), sotto «Colora tutta la riga» e visibile solo con quella accesa, spenta di fabbrica: la riga prende lo sfondo pieno del colore del suo tipo con il testo nero o bianco a contrasto, come i colori di WSJT-X e JTDX; l'etichetta nella colonna diventa un riquadro trasparente con il bordo. Guida nelle sei lingue piu' olandese e russo.
- Scheda Trasmissione: etichette corte dei pulsanti «B4 anni passati» e «Salta oggi/ieri» (il testo completo resta nel suggerimento) e lista dei messaggi subito sotto la riga del DX.
- Prove: tempo massimo piu' largo per la prova della forma dei paesi con i dati a 1:10 milioni, che con la suite completa a volte superava il limite. Librerie invariate rispetto alla 0.11.382.

## 0.11.382 - 2026-11-30

- Attivita' di banda, stazioni gia' lavorate (tutto spento di fabbrica): filtro «Nascondi le stazioni collegate oggi o ieri», anno dell'ultimo QSO accanto al nominativo e ordinamento per colonna con un clic sull'intestazione. Guida «Stazioni gia' lavorate» nelle sei lingue.
- FT4 si sceglie anche dal gruppo VHF · EME · Meteor (satelliti come RS-44, #83).
- Zoom ×1/×2/×4 della cascata dei modi digitali, centrato sul cursore di ricezione, ×1 di fabbrica (#139).
- Modi testuali (CW, PSK, RTTY, Olivia, MT63...): tasto «Auto» accanto a RX/TX nella barra di stato e nel menu Opzioni, spento di fabbrica e ricordato. Acceso, scrivere nella finestra di trasmissione apre da solo la trasmissione (stesse verifiche del pulsante TX) e, uscito tutto il testo, dopo 1,5 s senza tasti si torna in ricezione con la chiusura del pulsante RX (il motore finisce la coda). Le macro partono e si fermano come prima, nella stessa trasmissione; Esc, RX/TX e Ferma interrompono subito, anche mentre la trasmissione si sta ancora aprendo; una trasmissione aperta da Auto si chiude da sola a fine testo anche se Auto viene spento o si lascia la pagina; con <WORDMODE:ON> l'ultima parola senza spazio parte dopo la pausa; all'avvio non trasmette mai; in SSB disattivato. Corretto anche il testo scritto mentre la trasmissione si apriva, che spariva. Guida nelle sei lingue piu' olandese e russo; prove automatiche.
- «Trasmissione ferma»: notifica in alto al centro per 30 secondi con il nominativo dell'ultimo QSO e il motivo, al posto della barra rossa per due minuti con «QSO con — finito».
- Barra alta: il pulsante Opzioni sta prima di Monitora ed e' alto come gli altri, anche nel tema chiaro.
- Librerie e strumenti aggiornati: Rust 1.100.1, rusqlite 0.43, qrcode 0.15, mdns-sd 0.22, sha1 0.11, base64 0.23, minisign-verify 0.3, rfd 0.18, Tauri 2.12.7 (la 2.13 aspetta i plugin); interfaccia con Vite 8.4, Vitest 5.1, jsdom 31, jest-dom 8; Worker dei rapporti con wrangler 4.169.1 e TypeScript 7. Prove del display della radio sistemate.
- Gia' lavorati, come WSJT-X: ogni decode porta la data dell'ultimo QSO in log con chi trasmette sulla banda in uso (`last_qso`, per modo se «per modo» del nominativo e' acceso); due nuove opzioni della sequenza, spente di fabbrica e ricordate al riavvio: «Risp B4 solo se non lavorata quest'anno» (si risponde a chi e' gia' lavorato sulla banda solo se l'ultimo QSO e' di un anno precedente) e «Non rispondere a chi e' stato lavorato oggi o ieri» (come «Ignore stations worked today or yesterday» di WSJT-X: vale anche con Risp B4, per i chiamanti, la ricerca tra i CQ, Wait and Pounce e «Rispondi a tutti», sulla banda in uso; la scavalca solo il doppio clic). Prove automatiche.
- DX Cluster, cambio al server successivo piu' veloce: un server che accetta il collegamento ma non risponde viene dato per giu' dopo 15 secondi (prima restava «collegato» senza spot) e lo stato diventa «collegato» solo a nominativo inviato; appena entrati Aurora chiede gli ultimi 30 spot (`sh/dx 30`, salvo che l'utente l'abbia gia' fra i suoi comandi), cosi' la lista si riempie subito e non si aspettano gli spot nuovi.
- DX Cluster, riserva dal web: se tutti i cluster telnet sono giu' da almeno un minuto e mezzo, Aurora legge gli ultimi spot dal sito DX Summit (e, se non risponde, da HamQTH) ogni minuto, finche' un cluster telnet si ricollega: allora smette da sola. Solo lettura, niente nominativo ne' dati personali; gli spot hanno la sorgente «Web DX Summit» o «Web HamQTH» e nell'elenco dei server compare una riga di stato. Acceso di fabbrica, si spegne in Impostazioni › Log, cluster e servizi › DX Cluster. I cluster telnet gia' si collegano tutti insieme (se uno cade gli altri continuano e ognuno si riprova da solo). Prove automatiche sugli analizzatori delle due fonti e sulla regola di passaggio.
- Trasmissione all'avvio (#136): Aurora chiamava CQ da sola a ogni apertura anche con «Abilita Tx» spento, perche' all'avvio il pulsante AutoTX salvato acceso veniva rimandato alla sequenza come se fosse stato premuto (accende Abilita Tx e fa partire subito la sequenza); nel registro dell'utente: 66 tentativi su 68 avvii. Ora AutoTX acceso non si rimanda all'avvio e «Abilita Tx» parte sempre spento (scelta del proprietario, 2026-11-30), anche se era acceso alla chiusura. Prove automatiche.
- «Prova senza trasmettere» con OmniRig (#135): diceva «radio non collegata: controlla porta, velocita' e indirizzo CI-V» anche a collegamento riuscito, perche' guardava solo la lettura Hamlib della radio, che con OmniRig non esiste. Ora vale lo stato del collegamento, come nel resto della finestra. Prova automatica.

## 0.11.381 - 2026-11-30

- Barra alta: le famiglie dei modi hanno nomi veri («FT8 · FT4 · WSPR», «VHF · EME · Meteor», «Digimodi», «Satelliti»); i pulsanti di Fox, Contest, Statistiche, Log, Mappa DX e Propagazione stanno in un solo menu «Pagine»; nella seconda riga restano in vista Monitora e Ferma/Decodifica/Auto e gli altri interruttori (Hound, SWL, AGCc, Filtro, a7/a8, Multithread) sono nel menu «Opzioni».
- Satelliti: pannello «Antenna» a parte, con la bussola dell'azimut e un quarto di cerchio per l'elevazione (zenit 90°), con i gradi in cifre; azimut ed elevazione sono quelli LETTI dal rotore, non quelli comandati, e compaiono solo con il rotore collegato. Doppler e Rotore sono due schede separate e piatte. Orologio e pulsanti passano nella barra in alto. Cartina che riempie la scheda, menu dei paesi piu' trasparente e stretto, tabelle dei passaggi senza barre di scorrimento, ricerca e «Deseleziona tutti» sulla stessa riga. Nuova disposizione di partenza, scelta dal proprietario. L'elevazione si vede solo nei Satelliti: la scheda del rotore dei modi digitali ha soltanto la rotazione. La Guida e le Novita' descrivono tutto questo.
- Disposizione delle schede su un client remoto (telefono, tablet, portatile in rete): al ricaricamento la pagina riprendeva la disposizione del PC al posto della propria e le schede spostate tornavano com'erano; ora le chiavi di disposizione (`aurora.…`) sono proprie del client. Prove automatiche.
- Satelliti, manopola dell'IC-820H (#83, pacchetto D294ECE7): un clic della manopola porta la ricezione sul chilohertz intero, a meno di 300 Hz da quella scritta dal Doppler (piu' scritta con gli Hz del Doppler), e il giro non si vedeva: la riscrittura lo annullava («non riesco a salire di 1 kHz, il programma mi butta indietro»). Ora, se la radio rimanda gli Hz esatti, bastano 100 Hz di scarto per riconoscere il giro (con le letture arrotondate ai chilohertz la soglia resta 300 Hz). Prove automatiche, non sulla radio.
## 0.11.380 - 2026-11-30

- Modi testuali (PSK, RTTY, CW, Olivia...): il menu del modo in basso a destra ora e' in ordine alfabetico (prima seguiva l'ordine del motore, con SSTV e WEFAX in fondo); SSTV e WEFAX sono tra gli altri. Prova automatica sull'ordine.
- Reti dove `workers.dev` e' bloccato (Cina): i messaggi del proprietario (lettura e «visto»), i rapporti degli errori e i pacchetti di assistenza si provano prima sul sito di Aurora (`aurora.iu3wjq.com/rapporti/v1/...`) e, se non risponde o non ha la rotta, sul Worker di prima, come gia' facevano «attivo» e «battito». Funziona davvero solo quando il sito ha le rotte che girano al Worker (richieste alla sessione del portale); fino ad allora il ripiego sul Worker lascia tutto com'era. Prove automatiche sul crate `aurora`, non da una rete cinese.

## 0.11.379 - 2026-11-29

- DX Cluster: il primo cluster dell'elenco si riprovava ogni 10 secondi quando cadeva, e DXSpider (come gli altri) chiude un accesso dello stesso nominativo a meno di 30 secondi dal precedente e allunga il blocco a ogni tentativo: la stazione restava fuori per sempre (segnalazione del gestore di un cluster: 1048 chiusure in 2 ore per una sola stazione). Ora fra due accessi dello stesso nominativo allo stesso cluster passano sempre almeno 30 secondi (anche dopo una riapertura dei collegamenti dalle impostazioni), le attese crescono 30, 60, 120 secondi (300 per gli altri cluster) e tornano a 30 dopo una connessione stabile, e se il cluster dice per quanti secondi l'accesso e' bloccato («bloccato per N secondi», «login delayed for N secs») Aurora aspetta quel tempo piu' 5 secondi
- Controllo radio con HRD: se HRD risponde alla lettura del modo senza i due punti (solo «USB» invece di «Mode: USB») Aurora ora la capisce, e un modo che non si legge non fa piu' scollegare e ricollegare HRD a ogni giro: si tiene il modo di prima e si va avanti, solo un errore vero del collegamento lo riapre (segnalazione di un utente: «connects & disconnects every few seconds, can't read the mode»; versione di HRD e radio non note, correzione da confermare)

## 0.11.378 - 2026-11-29

- Macro premuta mentre si trasmette: il suo testo si accoda a quello gia' in coda, come nel programma di riferimento (prima ricominciava da capo e buttava il testo non ancora partito, scelta precedente del proprietario, ora cambiata su sua richiesta); se la macro finisce con `<RX>` si torna in ricezione a fine coda; `<TX>` da solo durante la trasmissione non fa niente

## 0.11.377 - 2026-11-29

- Barra dei modi: il pulsante «PSK · RTTY · SSTV» si chiama ora «PSK · RTTY · CW · SSTV»: il CW c'era gia' in quella pagina (si sceglie dal menu Modo) ma il nome non lo diceva e sembrava mancare
- Satelliti (#83, pacchetto 80BCBBE2 di Vladimir, 0.11.376): la manopola della radio puo' arrivare fino a 20 kHz oltre il bordo del transponder (il faro di RS-44 a 435,605 MHz sta sotto la banda 435,610-435,670: prima la frequenza tornava al bordo a ogni secondo e non si riusciva a sintonizzarlo ne' le stazioni vicine al bordo); IC-820H con trasmissione CI-V: una risposta tagliata non fa piu' ricordare il metodo di lettura sbagliato, che faceva fallire ogni prova successiva con «risposta non leggibile»
- Macro ancora piu' vicine al programma di riferimento (richiesta del proprietario: stesse macro, stessa funzionalita'): `<RX>`, `<RXC>` e `<RXE>` da soli durante la trasmissione tornano in ricezione quando il testo gia' in coda e' finito, senza buttarlo (per fermarsi subito c'e' `<ESCAPE>`); `<PTT>` e `<PTT:ON>` invertono il PTT, solo `<PTTON>` e `<PTTOFF>` lo accendono e lo spengono; `<TUNE>` da solo accorda fino a un secondo `<TUNE>` o `<ESCAPE>` (al massimo 60 s); un secondo `<ESCAPE>` entro mezzo secondo svuota anche la finestra di trasmissione; `<ACQDELAY:n>` accetta da 1 a 999 secondi; `<HIDETEXT>` e `<SHOWTEXT>` non cambiano niente sul canale audio (il testo in mezzo si trasmette)
- Log4OM2: opzione «Permetti di cancellare i QSO anche in Log4OM2» (Impostazioni > Log > Database di Log4OM, spenta di fabbrica, richiesta dal proprietario). Accesa, la scheda di modifica di un QSO di Log4OM2 mostra «Cancella anche da Log4OM2»: funziona solo dal PC e con Log4OM2 chiuso; Aurora fa prima una copia di sicurezza del database accanto al file (`<nome>.aurora-copia-<secondi>.sqlite`, le ultime dieci), blocca il file in esclusiva e toglie quella riga sola. Se Log4OM2 e' acceso o il file e' occupato non cancella niente. Nuovo `DELETE /api/v1/log4om/qsos/{qsoid}`
- Macro come nel programma di riferimento, come chiesto dal proprietario: `<CLEAR>` da solo non fa niente (prima cancellava le due finestre); `<AUTOCQ>` accende l'Auto CQ e fa partire subito la macro AutoCqText senza spegnerlo se e' acceso, e il testo che lo segue resta una normale parte della macro (solo `<ASAUTOCQ>` lo prende come chiamata); `<ACQ>` e `<AUTOCQRESUME>` lo accendono e ripartono al prossimo giro; `<TUNE>` accende e spegne l'accordo (anche `<ESCAPE>` lo ferma); `<PTT>` senza argomento inverte il PTT; `<GA>` dice il saluto dell'ora locale come `<GM>`, `<GE>` e `<GN>`, usando la macro `ga` dell'utente se c'e'; `<CLEARQSO>` chiede conferma se il QSO ha dei campi e non e' ancora a log, salvo Shift o Ctrl premuti

## 0.11.376 - 2026-11-29

- Satelliti, IC-820H con trasmissione CI-V: con la manopola girata la radio passa a un passo di sintonia piu' largo e rilegge la trasmissione a un multiplo di 1 kHz fino a 5 kHz dal valore scritto (145,957868 -> 145,956000); prima Aurora lo prendeva per un errore e spegneva la trasmissione CI-V per 16 secondi, ora lo accetta e la scrittura seguente corregge (#83)

## 0.11.375 - 2026-11-29

- Satelliti, RS-44: la banda di discesa e' 435,610-435,670 MHz (nel catalogo era 435,610-435,640): prima la manopola si fermava a 435,640 e la trasmissione si spostava del doppio della ricezione (#83). Prova su tutti i transponder lineari del catalogo.

- IC-820H: una trama rovinata sul bus CI-V mentre si gira la manopola (collisione) non ferma piu' la trasmissione per 30 s: la prima lettura si ripete subito e il nuovo tentativo arriva a 16 s (#83).

- Satelliti: la frequenza scelta con la manopola resta quella impostata (prima la ricezione riscritta finiva circa 90 Hz sotto: 435,620 diventava 435,619) (#83).

- Satelliti: Aurora non riporta piu' la manopola al punto di partenza nei primi secondi: conta la frequenza letta dalla radio dopo l'ultima scrittura, non quella comandata (#83).


## 0.11.374 - 2026-11-29

- Scheda DXCC: riga CW facoltativa (Impostazioni › Log › DXCC › Righe (modi) da mostrare), spenta di fabbrica (#132).

- Scheda DXCC: nuova opzione «DIG conta anche FT8 e FT4 non mostrate»: mostrando solo DIG, la riga raccoglie tutti i modi digitali e ogni paese si conta una volta per casella; spenta di fabbrica (#132).

- API: `GET /api/v1/dxcc-matrix` accetta `dig_ft8`, `dig_ft4` e `cw` (facoltativi, spenti se assenti).


- Log: quando la scheda di modifica di un QSO si apre da una riga del log di Log4OM2 (sola lettura) mostra in alto che si sta modificando la copia nel log di Aurora, e cancellando chiede una conferma diversa: «cancello solo la copia di Aurora, il QSO resta nel log di Log4OM2 (e nell'elenco) finche' non lo cancelli li'». Prima diceva solo «cancellare il QSO» e sembrava non funzionare (segnalazione del proprietario).

- Log: la riga del QSO appena salvato (provvisoria, nelle schede Log delle pagine FT8 e PSK · RTTY · CW) ora ha subito la frequenza e il locatore del QSO invece di restare vuota fino all'arrivo della riga vera; nella pagina dei modi testuali il log si rilegge subito e dopo 1,5, 4 e 8 secondi dal salvataggio, come nel pannello FT8, cosi' nome e paese arrivano prima. Prova in `justLoggedRow.test.ts` (segnalazione del proprietario).

## 0.11.373 - 2026-11-29

- Macro: `<ESCAPE>` ferma anche il resto della macro: i comandi dopo non si eseguono e il `<TX>` finale non parte (il testo scritto prima resta nella casella). Prove in `macroSemantica.test.ts`.

- Macro: `<CLEARNRR>` svuota il numero ricevuto e mette anche l'ora d'inizio del QSO ad adesso.

- Macro: `<PTTON>` e `<PTTOFF>` funzionano come comandi PTT invece di essere trasmessi come testo.

- Macro: `<WPM:RX>` porta la velocita' di trasmissione CW a quella ricevuta (prima veniva trasmesso come testo).


- Radio: Aurora non impone piu' alla radio il suo ultimo stato (scelta del proprietario: chi usa anche altri programmi non vuole che Aurora ricordi e imponga). All'avvio legge soltanto dov'e' la radio (frequenza, modo, potenza) e si adatta; alla chiusura la lascia dove l'hai lasciata. «All'avvio riporta la radio all'ultima frequenza e al modo» (chiave nuova `restore_on_start_v2`) e «Alla chiusura riporta la radio com'era» sono spente di fabbrica, anche per chi le aveva salvate accese; nuova scelta «Ricorda la potenza scelta in Aurora e rimettila al collegamento» (`remember_power`, spenta): senza, Aurora non scrive mai la potenza da sola. La potenza che Aurora ha cambiato la riporta comunque com'era alla chiusura. Testi e Guida in tutte le lingue, prova in `cat_config.rs`.

- Radio: la potenza RF che Aurora rimette all'avvio (quella scelta con + e −, ricordata in `potenza-rf.txt`) si riporta SEMPRE a quella che aveva la radio alla chiusura, anche con «Alla chiusura riporta la radio com'era» spenta (che dalla 0.11.371 e' spenta di fabbrica e prima la riportava insieme a frequenza e modo): senza questa correzione la radio poteva restare a mezza potenza dopo aver usato Aurora (segnalazione del proprietario, FT-2000). Prova esistente in `extras.rs`; la chiamata ora e' in `cat.rs`.

- Macro: `<ANYQSOBEFORE>` (uguale a `<ANYQSOBEFOREDATE>`) scrive la data dell'ultimo QSO con quel nominativo; prima restava nel testo come comando sconosciuto. Prova in `macroLang.test.ts`.
- Macro: nuovi comandi `<CALL:nominativo>`, `<RSTS:rapporto>` e `<NRS:numero>`, che mettono quel valore nel QSO (i comandi che seguono nella stessa macro lo usano gia'). Prima l'argomento si ignorava e il comando scriveva il valore vecchio. Prova in `macroLang.test.ts`.
- Macro: `<CLEARWINDOW>` e `<CLEARRXWINDOW>` scritti dopo un `<RX>` puliscono la finestra di ricezione quando si e' tornati in ricezione, nell'ordine dello script (con `<CLEARWINDOW>` anche quella di trasmissione). Prima la ricezione si puliva subito, prima di trasmettere, e a fine macro la finestra conteneva di nuovo le righe trasmesse: sembrava non pulire niente. Prova in `macroPlan.test.ts`.
- Macro: una macro con solo `<RX>`, `<RXANDCLEAR>`, `<RXC>` o `<RXE>` premuta mentre si trasmette torna davvero in ricezione: il testo non ancora partito si butta (come per ogni macro premuta in trasmissione) e la trasmissione si chiude; con `<RXANDCLEAR>`/`<RXC>` poi si pulisce la finestra di trasmissione. Prima si chiudeva soltanto e la radio restava in trasmissione fino alla fine del testo in coda. `<TXTOGGLE>` resta com'e' (torna in ricezione a fine testo). Prova in `macroRestart.test.ts`.
- Novita': in ogni versione compare anche la voce «Correzioni di bug minori e piccoli miglioramenti» (finora era solo nelle note di rilascio su GitHub), in tutte le lingue; aggiunta alle versioni dalla 0.11.366 e da ora a ogni versione (`TASK.md`).

## 0.11.372 - 2026-11-29

- Macro: vanno in sequenza, come sono scritte. Un `<RX>`, `<RXANDCLEAR>` o `<RXC>` prima del `<TX>` non ha niente da chiudere (non si sta trasmettendo): pulisce soltanto e il testo dopo il `<TX>` parte. Prima il testo dopo quel comando restava fermo nella finestra e la macro (per esempio `<CLEARTXWINDOW> <RXANDCLEAR> <TX> <FIXSTARTTIME><CALL> DE <MYCALL> K<RX>`) non trasmetteva. Prova in `macroPlan.test.ts` (segnalazione del proprietario).

## 0.11.371 - 2026-11-29

- Cliccando «PSK · RTTY · SSTV» da un'altra pagina la radio torna a spostarsi sul piano di banda del modo (CW sui 20 m: da 14,074 a 14,025 MHz) e non compare piu' l'avviso rosso «… su una frequenza di PSK». Il modo si leggeva dalla cache condivisa della pagina dei modi testuali, che la pagina appena aperta rinfresca a ogni evento di ricezione: due rinfreschi durante la lettura la annullavano (`CancelledError`) prima ancora del comando di frequenza. Ora il modo si legge con una richiesta propria (`retuneEnteringText`). Prova in `modeRetuneEnter.test.ts`.

- Satelliti, IC-820H con trasmissione CI-V: se la radio rilegge la frequenza di trasmissione arrotondata ai chilohertz (scritto 145.963895, riletto 145.963000, passo di sintonia in FM) non e' piu' una scrittura sbagliata e il ripiego non si spegne; un chilohertz esatto di scarto resta un errore. Prova in `ic820h_civ.rs` (#83, pacchetto di Vladimir).

- Quando cambiando pagina o modo la radio non si sposta sul piano di banda, l'avviso rosso («La radio non si è spostata su una frequenza di …») ora dice anche il motivo: il testo del core (CAT) o il codice dell'errore, per capire perche' (segnalazione del proprietario: l'avviso compare sempre cliccando PSK · RTTY · SSTV e la frequenza resta quella dell'FT8; causa ancora da trovare con il pacchetto).

## 0.11.370 - 2026-11-29

- Scheda Log (pagine PSK · RTTY · CW e FT8): il doppio clic modifica il QSO anche quando la riga viene dal log di Log4OM2 (sola lettura) o e' appena stata salvata e non ha ancora un numero: Aurora cerca lo stesso QSO (nominativo, banda, modo, giorno, ora entro 15 minuti) nel suo log interno e apre la scheda di quella copia, con l'avviso che Log4OM2 non cambia. Niente piu' esportare e reimportare per correggere data e ora. Prova in `lib/internalQso.test.ts`.

- Alla chiusura di Aurora la radio resta dove e' (era la scelta «Alla chiusura riporta la radio com'era prima di aprire Aurora», accesa di fabbrica: cambiava frequenza e modo senza che si capisse perche'). Ora e' spenta di fabbrica e la chiave e' nuova (`restore_on_exit_v2`), cosi' anche chi l'aveva salvata accesa riparte da spenta; chi la vuole la riaccende in Impostazioni › Radio (CAT e PTT). All'avvio Aurora continua a ricordare l'ultima frequenza e il modo (`restore_on_start`, acceso). Prova in `cat_config.rs`, testi in sei lingue piu' olandese e russo, Guida.

## 0.11.369 - 2026-11-29

- Pagina PSK · RTTY · CW, scheda Log: doppio clic su un QSO del log interno di Aurora apre la scheda per correggere ogni campo o eliminare il QSO (come gia' nel pannello Log delle modalita' veloci); col log di Log4OM2, in sola lettura, compare l'avviso che non si puo' modificare.

- Corretto: premendo piu' volte «Salva» (dischetto o Invio sul nome) lo stesso QSO veniva annunciato e messo a log piu' volte (tre righe uguali nel pannello Log). Ora un salvataggio alla volta nella pagina, il pannello mostra una riga sola e il servizio ignora lo stesso QSO (nominativo, banda, modo, minuto) gia' scritto un attimo prima.

- Pagina PSK · RTTY · CW, scheda Log: il QSO appena salvato compare subito in cima (anche prima che Log4OM lo riscriva), come negli altri pannelli, cosi' in CW si capisce che e' stato messo a log; sparisce quando il log vero lo ha o dopo 2 minuti.

## 0.11.368 - 2026-11-29

- CW, RTTY e PSK non condividono piu' la frequenza audio: il servizio ricorda i toni (ricezione, trasmissione, Lock) per modo (`mode_tones`, famiglie CW, RTTY, tutti i PSK, gli altri uno per uno) e li rimette al cambio di modo; la prima volta in CW il tono e' 700 Hz, dentro il filtro della radio. Prova in `service.rs`.

- Avviso quando il tono di trasmissione (audio dalla scheda) supera 2700 Hz, fuori dal filtro tipico della radio: un messaggio quando il clic sulla cascata lo porta fuori e una nota in Impostazioni › Modi › Ricezione e trasmissione.

- Opzione CW «Il clic sul segnale porta la radio sul tono (700 Hz)» (spenta di fabbrica, serve il CAT, solo senza Lock): il clic sulla cascata sposta la frequenza della radio perche' il segnale cada su 700 Hz. Sei lingue piu' olandese e russo, Guida.

## 0.11.367 - 2026-11-29

- Corretto: in CW (tono dalla scheda audio) la trasmissione si fermava ogni volta dopo 0,3 s con «ROS 5.00 oltre la soglia»: la radio dava un ROS senza senso quando non usciva potenza (tasto alzato, trasmissione aperta senza testo) e il controllo del ROS fermava la Tx. Ora il ROS si controlla solo se la radio dice che sta mandando almeno 0,5 W (se la radio non da' la potenza, come prima). Prova in `engine-native/src/rig.rs` (pacchetto A704B8A0).

- Impostazioni › Accesso e assistenza › Assistenza: dopo l'invio del pacchetto accanto al codice c'e' il pulsante «Copia codice» (copia negli appunti e mostra «Codice copiato»); lo stesso nella finestra dopo un crash. Sei lingue piu' olandese e russo.

- Servizio dei rapporti: `GET /v1/utilizzo` aggiunge `per_paese_totale` (paese, installazioni, prima) su tutte le installazioni, perche' `per_paese` conta solo chi ha aperto Aurora oggi e il portale non vedeva i paesi di chi non l'apre nei giorni della sincronizzazione (es. India). NON ancora messo in linea (serve `wrangler deploy` con il via libera del proprietario).

- Satelliti, IC-820H con trasmissione CI-V: se la manopola della radio viene girata durante il ciclo di scrittura (la ricezione riletta dopo il ritorno si sposta di qualche chilohertz sulla stessa banda) non e' piu' un errore: il ripiego non si spegne per 15 s. Restano errori il ritorno sulla banda sbagliata. Prova in `ic820h_civ.rs` (#83).

## 0.11.366 - 2026-11-28

- CW, il BPF (passabanda) automatico segue il filtro scelto: con la larghezza del BPF non fissata a mano vale il filtro, mai sotto gli 80 Hz di base; cosi' cambiando il filtro 100/150/250/500/1000 Hz cambia davvero la banda ricevuta (prima, con il BPF acceso a 80 Hz, tutti i filtri sembravano uguali). Prova in `service.rs`.

- Corretto: nelle Impostazioni › Desiderati (Wanted) andando a capo nelle caselle dei nominativi, prefissi, paesi e griglie il cursore tornava alla riga prima e le voci si incollavano; ora il testo scritto resta com'e' dopo il salvataggio automatico (#131).- CW: quando il BPF e' acceso ed e' piu' stretto del filtro scelto, nella barra in basso compare l'avviso «BPF 80 Hz restringe il filtro a 1000 Hz» (con spiegazione nel suggerimento): il BPF taglia prima del decodificatore e il selettore sembrava ignorato. Non cambia nessun comportamento.

- Cascata del CW: la banda sfumata della larghezza del filtro e' piu' visibile (tinta al 30 % invece del 16 %, con i due bordi tratteggiati), perche' nelle schermate della 0.11.365 non si distingueva dalla cascata (`digi-extra-rx.css`).

- Impostazioni › Radio (CAT e PTT), modo scritto nella radio anche con OmniRig (Roberto, #129): «Modo per FT8/FT4 e gli altri modi digitali» e «Modo per il CW» ora si scrivono anche con OmniRig (`Rig.Mode`): USB dati = DIG-U, LSB dati = DIG-L, CW = CW-U, CW inverso = CW-L, USB e LSB; la RTTY, che OmniRig non ha, diventa il modo digitale (RTTY = DIG-L, RTTY inverso = DIG-U). Si scrive a ogni cambio di frequenza (anche con lo Split DX) e all'entrata e all'uscita dal CW, mai in trasmissione e solo se OmniRig da' quel modo come scrivibile per la radio (altrimenti un avviso nel registro, una volta). Con «Non toccare» resta tutto come prima. Provato con le prove automatiche, non con OmniRig e una radio vera.
- Impostazioni riordinate, ogni pagina con un tema solo (le scelte fatte restano tutte, cambia solo dove si trovano):
  - Modi › FT8 · FT4 › «Messaggi e filtri» si chiama «Filtri della lista» e tiene solo i filtri di Attivita' di banda e Finestra RX.
  - «CQ e novita'» (cosa elenca la finestra) ha una pagina sua: Modi › FT8 · FT4 › CQ e novita' (indirizzo `#/impostazioni/cqnews`).
  - Il vecchio riquadro «Schermo» e' diviso: righe vuote, separatore, miglia, i miei Tx, paese e bandiera, distanza, azimut, DT, eta', svuota al cambio, righe di Log4OM2 e «Ripristina» vanno in Aspetto e avvisi › Aspetto › «Lista e unita'»; Esc ferma la trasmissione, doppio clic, conferme e pulsanti Tune / Log QSO vanno in Modi › FT8 · FT4 › Sequenza › «Comandi e avvio».
  - Modi › Comune a tutti i modi › «Registrazione e comportamento» si chiama «Registrazione dei QSO» (registrazione del log e ALL.TXT); «Monitor spento all'avvio» e' in Sequenza › «Comandi e avvio», «Filtro del log» (nominativo, locatore, da data) in Evidenziazioni e colori, accanto ai gia' lavorati.
  - Aspetto e avvisi › «Colori» si chiama «Evidenziazioni e colori».
  - «Finestre della pagina FT8» (sposta e ridimensiona, disposizione iniziale di tutte le finestre) passa da Aspetto a Aspetto e avvisi › Finestre; gli Effetti a tema sono l'ultimo riquadro di Aspetto.
  - WEFAX e' una pagina diretta di Modi (prima un ramo con una pagina sola); il vecchio indirizzo `modewefax` porta li'.
  - Satelliti: le pagine si chiamano «Doppler» e «Rotore e inseguimento».
  - Guida, olandese e russo aggiornati; l'albero completo e' in `docs/impostazioni-albero.md`.
- Nuova opzione «Orologio interno corretto (senza amministratore)» in Impostazioni › Stazione › Orologio, spenta di fabbrica: Aurora usa lo scarto misurato con NTP per allineare da sola i periodi FT8/FT4 e degli altri modi a periodi (inizio della trasmissione, divisione dei periodi in ricezione e DT, orari dei QSO e di ALL.TXT) senza cambiare l'ora di Windows e senza amministratore. Il nuovo scarto si applica solo fra un periodo e l'altro e mai con una trasmissione pianificata o in corso; vale fino a ±5 s e con una misura di al massimo 30 minuti (rinnovata ogni 10), altrimenti torna a zero e la pagina lo dice. Con la correzione attiva l'avviso «Orologio sbagliato» diventa informativo («corretto da Aurora: +1049 ms»). Opzione spenta: tutto come prima.
- Satelliti, ripiego a due VFO / CI-V dell'IC-820H: l'intervallo «Aggiorna la trasmissione ogni (s)» scende fino a 1 secondo (prima 2; Vladimir, #83); resta 10 s di fabbrica. Prova nelle impostazioni dei satelliti (`mode-sat`).
- Satelliti, trasmissione CI-V dell'IC-820H (#83): la pausa minima fra due scritture della trasmissione scende da 5 s a 1 s, cosi' l'intervallo scelto vale davvero (con 1-2 s la trasmissione seguiva comunque ogni 5 s o piu'). Con la stessa opzione accesa, una lettura della radio fuori dalle bande 2 m e 70 cm (trama CI-V rovinata mentre si gira la manopola, per esempio 35,678 MHz invece di 435,678) non toglie piu' l'attesa della manopola: prima Aurora la prendeva per un salto e riscriveva la ricezione al punto di partenza. Al massimo tre letture rovinate di fila; le altre radio e l'opzione spenta come prima. Provato solo con le prove automatiche, non con la radio.
- Impostazioni › Radio (CAT e PTT), modo scritto nella radio come in WSJT-X e JTDX (Roberto, #129): oltre a «Non toccare», USB e USB dati si possono scegliere LSB, LSB dati (DATA-L / PKTLSB), CW (CW-U), CW inverso (CW-L / CWR), RTTY (RTTY-L) e RTTY inverso (RTTY-U / RTTYR), con i nomi della radio. Nuova scelta «Modo per il CW», usata mentre una pagina dei modi testuali e' in CW (anche con il WinKeyer); il campo di prima si chiama ora «Modo per FT8/FT4 e gli altri modi digitali». Si scrivono con Hamlib, Cat4OM, FT-991(A) Link e Ham Radio Deluxe se la radio ha quel modo (un modo rifiutato non si riscrive e l'avviso nel registro esce una volta sola); TCI non ha CW inverso ne' RTTY; con OmniRig il modo non si scrive, come prima. Di fabbrica non cambia niente: «Non toccare» per i modi digitali e «Non cambiare» per il CW (vale il modo dei modi digitali), e i file delle impostazioni vecchi si leggono uguali. Provato con le prove automatiche, non con la radio.
- Modi testuali, «Risparmio energia» di BIGScan (#130) nelle impostazioni del modo CW e PSK: «Automatico» (di fabbrica) riduce BIGScan (CW, PSK e Radar RTTY) a 16 canali e a meno processore se il PC che apre la pagina ha meno di 6 processori logici o meno di 4 GB, oppure se il decodificatore non sta al passo per 30 secondi (resta ridotto finche' non si cambia l'impostazione); «Acceso» lo riduce sempre, «Spento» lascia tutto come prima. Con il carico ridotto la pagina lo dice («BIGScan ridotto per proteggere questo PC»). Sui PC potenti non cambia niente. Misura del costo di CW e BIGScan in `docs/prestazioni-cw.md` (prova `prestazioni_cw`), requisiti del PC nei README e voce «PC lento o che si scalda» nella Guida.
- Nuova opzione «Attivatore POTA» (Impostazioni › Modi › FT8 · FT4, pagina propria accanto a «CQ speciali», #115 di ctobio), spenta di fabbrica: sopra il log della pagina FT8 un riquadro con il parco (IT-0001), «Inizia attivazione», il tempo, i QSO validi (la stessa stazione una volta per banda, modo e giorno UTC, come vuole POTA) e totali, e «Chiudi ed esporta», che scrive AAAAMMGG-NOMINATIVO-PARCO.adi con MY_SIG = POTA e MY_SIG_INFO = il parco nella cartella del salvataggio ADIF automatico (o in quella dei dati) senza sovrascrivere file gia' presenti. L'attivazione resta anche riavviando Aurora; lo spot e' in preparazione.
- «CQ speciali», nuova opzione «Doppioni POTA» (spenta di fabbrica, #115): un «CQ POTA» di una stazione gia' lavorata perde l'etichetta «gia' lavorata» e torna buono per la risposta automatica se oggi (giorno UTC) non e' a log sulla stessa banda e nello stesso modo. Il cambio di parco non si riconosce: ne' il CQ ne' il log dicono il parco.


## 0.11.365 - 2026-11-28
- ROS alto in trasmissione: l'avviso «Trasmissione fermata: ROS ... oltre la soglia» sparisce subito quando il ROS letto dalla radio, in trasmissione (per esempio nel Tune dopo aver sistemato l'accordatore), torna sotto la soglia, senza aspettare i due minuti. In ricezione una lettura buona non lo toglie.

- Nuova sezione «Effetti a tema» in Impostazioni › Aspetto: neve con pochi fiocchi piccoli solo dentro il nome «AURORA by IU3WJQ» e luci a filo (verde, viola, ambra, azzurro, lampeggio lento) in uno spazio loro sul bordo alto dell'intestazione, che non copre niente. Ognuno ha «Automatico / Acceso / Spento»: di fabbrica la neve e' Automatica (dal 1° dicembre al 6 gennaio e solo sui PC potenti: almeno 6 processori, 4 GB e una misura dei fotogrammi sopra 45 al secondo) e le luci Spente. Solo CSS, fermi con la finestra nascosta e immobili con il movimento ridotto; colori per tema chiaro e scuro (`lib/themeEffects.ts` con prove, `components/ThemeEffects.tsx`, `styles/themeEffects.css`). Guida e traduzioni.

## 0.11.364 - 2026-11-28
- Nuova opzione «CQ speciali» (Impostazioni › Modi › FT8 · FT4, #115 di ctobio), spenta di fabbrica: riconosce in FT8 e FT4 i CQ POTA, SOTA, IOTA, WWFF e QRP («CQ POTA IU3ABC IO91», anche con /P o fra < >) e li segna con una pillola nella colonna Etichetta dell'attivita' di banda (prima del messaggio se la riga ha gia' un'etichetta). Per ogni tipo si sceglie se mostrare l'etichetta e se suonare (evento «CQ speciale» degli avvisi sonori: al primo CQ di un nominativo, non piu' di una volta ogni 10 minuti per lo stesso nominativo, con volume e silenzio in trasmissione rispettati). Con «Cerca il parco negli spot POTA» (spento di fabbrica) il core legge ogni 90 s gli spot pubblici di api.pota.app senza mandare dati personali (`GET /api/v1/online/pota`) e l'etichetta mostra il parco, per esempio «POTA IT-0001». La pagina e' ordinata in riquadri brevi con una frase di spiegazione (riconoscimento ed etichetta, avvisi sonori, parco dagli spot POTA con la nota sulla privacy, risposta automatica, invio spot «in preparazione») e una tabella per tipo con le colonne etichetta, avviso sonoro e risposta automatica; l'interruttore generale in cima spegne tutto. Nuova regola dell'Automazione «CQ speciale» (`reply_to_special`, vuota di fabbrica), che si sceglie dalla colonna «Risposta automatica» e si salva con Applica: quando e' libera l'Automazione risponde ai CQ dei tipi scelti, mai a una stazione gia' lavorata su quella banda, con le stesse condizioni e protezioni delle altre risposte (modo reale e Abilita Tx per trasmettere, tentativi, tetti, fascia oraria, esclusioni, filtri). Niente invio di spot.

## 0.11.363 - 2026-11-28
- Barra in basso delle pagine testuali: la frequenza, la larghezza del filtro CW, lo spostamento e il baud dell'RTTY non hanno piu' due bordi uno dentro l'altro (il contenitore `label.digi-st` ne disegnava uno attorno alla casella che ha gia' il suo); regola in `bozze.css`.

- CW, nuovo menu «Larghezza del BPF» (Opzioni, 50, 80, 120, 150, 250 o 500 Hz, di fabbrica 80 come prima): il passabanda acceso con BPF e' un filtro a parte davanti al ricevitore, diverso dalla banda del filtro CW, ed era fisso a 80 Hz senza nessun comando (la banda gialla nella cascata restava stretta anche con il filtro a 1000 Hz). Guida e traduzioni.

- Mappe, zoom fluido: durante lo scorrimento non compare piu' lo sfondo blu con le linee (le tessere venivano scartate e ricaricate a ogni fotogramma). Ora la vista si sposta come lo zoom a due dita di Leaflet (`pinch`): le tessere gia' presenti si scalano e quelle del livello giusto si caricano una sola volta, alla fine (`lib/smoothZoom.ts`).

- Schermata di avvio: l'elenco dei modi comprende ora anche QPSK31, Amtor, Olivia, Contestia, Throb, MT63, WEFAX e i satelliti (SAT).


## 0.11.362 - 2026-11-28
- Nuova opzione «Registra solo dopo il 73» (Impostazioni › Modi › Comune a tutti i modi › Registrazione e comportamento, chiave `LogAfter73`, #125 di Pere): spenta di fabbrica come WSJT-X (il QSO si registra al primo 73/RR73 trasmesso); accesa, se chiudi tu con l'RR73 il QSO si registra solo quando arriva il 73 dell'altro (stato `Fin`/`R73` del sequenziatore) e, se non arriva, non si registra; se rispondi a un CQ e l'altro ha chiuso con RR73 si registra come sempre. Prove in `scenari.rs`, Guida e traduzioni.

- Cascata del CW: la larghezza del filtro del decodificatore si vede come banda sfumata attorno al cursore (`shadeHz` in `DigiWaterfall`).

- Mappe (Mappa DX, Mappa e Propagazione): zoom fluido. La rotella e i pulsanti + e - non saltano piu' di mezzo livello alla volta ma scorrono verso il livello voluto fotogramma per fotogramma, restando fermi sul punto sotto il cursore (`lib/smoothZoom.ts`; l'animazione di Leaflet resta spenta).

- Modi testuali: cambiando modo dal menu, da una macro (`<MODE:...>`) o dai pulsanti, la radio va sulla frequenza del piano di banda del nuovo modo, nella banda di adesso (prima succedeva solo entrando da un'altra pagina). Elenco dei piani in `textPlanOf` (`lib/modeRetune.ts`).

- Cambiando a FST4 da una banda senza righe FST4 (per esempio i 20 m) la radio non salta piu' a 136 kHz (2200 m, la prima banda dove il modo esiste): il salto alla prima banda vale solo per i modi che esistono dai VHF in su (MSK144), con prova in `modeRetune.test.ts`.

- Cascata del CW: un solo cursore sulla frequenza (come il PSK) invece della coppia di marcatori larga come il filtro, che e' quella dell'RTTY (mark e space).

- SSTV: la ricezione non parte piu' da sola sul rumore (modo riconosciuto «dal ritmo delle righe, senza VIS» con sincronismo all'8 %). Gli impulsi di sincronismo devono essere un tono fermo (medie di 1 ms entro 160 Hz), della durata giusta del modo e uguali tra loro (frequenza entro 60 Hz, durata entro 2 ms), con quattro intervalli di fila (prima tre); un'immagine partita senza VIS con meno di sei sincronismi trovati e senza sincronismo da 4 s si lascia (prima 30 s). Prova su rumore in `syncdetect.rs`.

- Selettore delle frequenze: tre decimali (14,229 invece di 14,2290 per qualche hertz di scarto della manopola); quattro solo per le frequenze a centinaia di Hz (7,0475).

- FT4: la trasmissione parte a 0,3 s dall'inizio del periodo come WSJT-X (`Modulator.cpp`, `m_nsps == 576`), non a 0,5 s come l'FT8.

- UltraFOX, ricezione: prima di cercare il sincronismo si ripulisce l'audio come `sfrx_sub.f90` di WSJT-X 3.3 (nuovo `engine-native/src/ultrafox_clean.rs`). `sfox_remove_ft8`: si sottraggono i segnali FT8 tra 500 e 2500 Hz; il Hound riusa i messaggi che il decodificatore FT8 ha gia' trovato nello stesso periodo (toni ricostruiti dal testo, sottrazione adattiva), quindi FT8 non si decodifica due volte; senza elenco gira un mini decodificatore (una passata, sincronismo 1,5, 100 candidati, solo propagazione di credenze). `sfox_remove_tone`: una portante fissa (picco stretto, larghezza sotto 2,5 Hz) tra `fsync - 50` e `fsync + 1550` Hz si toglie con filtro a coseno quadro di 8001 campioni, sull'audio reale. Prima un FT8 forte o un tono vicino a 750 Hz rubavano il picco del sincronismo e la Fox non si agganciava. Misurato in release: 43 ms per sottrarre 8 FT8 gia' noti, 5 ms per la portante, 81 ms il mini decodificatore (solo senza elenco). Da provare in onda con una Fox SuperFox vera.

- OSD (LDPC di FT8, FT4, FST4): corretti i «pivot mancanti» come in WSJT-X 3.3.0 beta 11. Quando le colonne piu' sicure sono dipendenti e una riga dell'eliminazione di Gauss non trova il pivot, la riga si salta e le distanze dei candidati si calcolano su tutti i bit (prima in FT8/FT4 la decodifica era scartata, in FST4 si usava una scorciatoia valida solo a matrice sistematica). Prova automatica con parola di codice il cui supporto sta tra i bit meno sicuri (`osd_con_pivot_mancanti_decodifica`).

## 0.11.361 - 2026-11-27
- Corretto un difetto della 0.11.354 (#113): lo Split di Aurora e' acceso di fabbrica, quindi l'arresto della trasmissione quando il DX risponde a un altro non scattava mai per nessuno. Ora l'eccezione del pile-up vale solo se anche la radio e' davvero in split (`engine-native/src/tx.rs`); tornano verdi le prove `a_dx_answering_someone_else_halts_the_transmission_in_progress` e `the_reason_for_an_automatic_stop_is_shown_as_an_alert`.
- UltraFOX, ricezione: gli `i3` da 4 a 7 si leggono come `i3` = 0 (nove stazioni) e il riconoscimento del CQ confronta la parola esatta «CQ», come `sfox_unpack.f90` (prima «CQ_DX» e simili erano scambiati per CQ).
- UltraFOX, ricezione: soppressione delle portanti fisse («birdie») come `sfox_demod.f90` (istogramma dei picchi sui 151 simboli: un tono che e' il picco in piu' di 12 simboli, o quattro adiacenti in piu' di 20, si porta al livello del rumore); una portante dentro i 1500 Hz del segnale non impedisce piu' la decodifica. Misurato: soglia invariata (circa -16 dB in 2500 Hz), 0,6 s al massimo per periodo.
- UltraFOX, ricezione: 100 spostamenti di frequenza e di tempo come `qpc_decode2.f90` (erano 10; misurati 0,5 s al massimo in release per periodo) e prima prova con le energie normalizzate (`pyd=py0`), poi le probabilita', poi quelle scosse, come in WSJT-X.
- UltraFOX: i nominativi non standard scritti fra «<>» (es. `<K1ABC/P>`) vanno nell'hash a 22 bit come in SuperFox di WSJT-X (`pack28_for_state` e controllo `valid_sfox_call`), e in ricezione tornano per nome se l'hash e' gia' noto (memoria degli hash del motore) invece di «<...>»; senza parentesi restano rifiutati, come in WSJT-X.
- UltraFOX: nel testo libero uno spazio in posizione 13 passa davanti alla prima meta' (`packtext77` di WSJT-X fa `adjustr`), cosi' il messaggio e' quello che trasmette SuperFox; un testo di soli spazi non porta piu' punti.
- UltraFOX: la trasmissione parte a 0,4 s dall'inizio del periodo, come SuperFox di WSJT-X 3.3 (`Modulator.cpp:166`), non a 0,5 s come l'FT8; gli altri modi restano invariati (`TxRequest::start_delay`).
- Se la finestra di Aurora non si apre (WebView2 mancante o guasto), il messaggio che spiega cosa fare non fa piu' andare in panic Tauri («event handler is re-entrant», pacchetti `E1E086DE` e `9CFC1E66`, 0.11.358, utente olandese con errore 0x80070002): ora gira su un thread suo.

## 0.11.360 - 2026-11-27
- Crediti: «Informazioni», `THIRD-PARTY-NOTICES.md` e `qpc.rs` citano Nico Palermo, IV3NWV, per le tabelle e l'algoritmo del codice polare q-ario di SuperFox, usati in Aurora con il suo permesso.

## 0.11.359 - 2026-11-27
- Hound: la riga di una Fox con il secondo Hound non risolto (`IU3ABC RR73; <...> <FOX> -10`) ora chiude e registra il QSO del primo, come WSJT-X 3.3.0 beta 11; il rapporto deve essere valido (da -50 a +49) come in WSJT-X.
- Pulsanti macro F1-F8: il testo sale un poco e il numero del tasto in basso a destra e' piu' piccolo, cosi' non si sovrappongono piu'.

## 0.11.358 - 2026-11-27
- Guida › FAQ, nuova voce «Su Mac: Aurora non è approvata o non si può aprire» (fm5dn, #122): spiega il blocco di Gatekeeper (la versione per Mac non è firmata né notarizzata) con i passi: clic destro › Apri, «Apri comunque» in Privacy e sicurezza, `xattr -dr com.apple.quarantine`; otto lingue (`guide-faq.ts`, `faq-macos`).

- Nuovo modo QPSK31 nei modi testuali (menu Modo, ricezione, trasmissione dalla finestra TX e dalle macro, <MODE:QPSK31>): PSK31 a quattro fasi con codice convoluzionale (vincolo 5, 1/2) e decodifica di Viterbi, convenzioni di fldigi, fasi invertite da sole con la radio in LSB, coda di 72 zeri perche' anche fldigi stampi l'ultimo carattere. Provato contro il ricevitore QPSK di fldigi (oracolo) e ad anello chiuso con rumore e scostamenti; da provare in onda. FSK31 resta «presto»: nessuna specifica pubblica affidabile dei toni. Guida e «Informazioni» in otto lingue.
- Nuovo modo Throb nei modi testuali (menu Modo con la variante THROB1/2/4 e THRBX1/2/4, ricezione, trasmissione dalla finestra TX e dalle macro): coppie di toni lentissime come in fldigi, toni rovesciati da soli con la radio in LSB, squelch sempre acceso, AFC fino a mezzo passo fra i toni, ADIF THRB con il sottomodo. La nostra onda e' quella di fldigi campione per campione, fldigi la riceve e noi riceviamo la sua (oracolo); prove ad anello chiuso con rumore e scostamenti; da provare in onda. Guida e «Informazioni» in otto lingue.
- Nuovo modo Amtor FEC (SITOR-B, modo collettivo B) nei modi testuali (menu Modo, ricezione, trasmissione dalla finestra TX e dalle macro): FSK 100 baud e 170 Hz, codice CCIR 476 a 7 bit con le due copie a cinque caratteri e la scelta fra le copie, fasatura all'inizio e in attesa, mark e space scambiati da soli in LSB, ADIF TOR/AMTORFEC. Solo il modo FEC: l'ARQ (A) richiede risposte entro pochi millisecondi e non si fa in sicurezza. Provato contro il SITOR-B di fldigi (fldigi riceve il nostro, noi il suo) e ad anello chiuso con rumore e scostamenti; da provare in onda. Guida e «Informazioni» in otto lingue.
- Nuovo modo MT63 nei modi testuali (menu Modo con la variante MT63-500S/L, 1000S/L, 2000S/L e l'integrazione lunga, ricezione, trasmissione dalla finestra TX e dalle macro, <MODE:MT63-1000L>): 64 portanti in BPSK differenziale con il codice di Walsh e l'interleaving di Pawel Jalocha, come in fldigi; testo ASCII a 7 bit, 16 simboli di attesa all'inizio, svuotamento dell'interleaving e simbolo di disturbo alla fine, spettro rovesciato da solo con la radio in LSB, ricevitore che cerca il segnale fino a 8 portanti sopra e sotto, squelch su aggancio e rapporto del decodificatore, ADIF MT63. La nostra onda e' quella di fldigi campione per campione, fldigi la riceve in tutte e sei le varianti (anche in LSB), noi riceviamo la sua e sullo stesso segnale rumoroso il nostro ricevitore da' gli stessi caratteri di quello di fldigi. Senza i toni di sintonia iniziali di fldigi. Da provare in onda.

## 0.11.357 - 2026-11-26
- Guida, Olivia e Contestia: un passo dice che i due modi sono ancora da provare in onda (provati solo con prove automatiche contro fldigi) e come segnalare i problemi. Otto lingue.
- Modi testuali, sensibilita' di Aurora BIGScan (Impostazioni del modo CW e PSK, «Sensibilita' BIGScan»): Alta (soglia che apre i canali 2 dB piu' bassa: piu' stazioni deboli, piu' canali falsi), Media (di fabbrica: la soglia di sempre, stessi risultati di prima, provato da `bigscan_sensitivity_medium_is_unchanged` in CW e PSK) e Bassa (3 dB piu' alta: meno falsi). Vale subito, si salva come le altre preferenze (`band_sensitivity`); in RTTY non cambia niente. I valori -2/+3 dB non sono ancora misurati sul banco BIGScan.
- Cascata dei modi testuali, tasto destro › «Che modo e'? (suggerimento)»: dalle righe degli ultimi 30 s propone il modo piu' probabile del segnale sotto il mouse (CW, portante ferma, RTTY con lo spostamento, PSK31, PSK63, FT8, FT4 o «segnale largo») con come decodificarlo; e' solo un suggerimento e non cambia mai modo. Si basa su larghezza, righe e pause (ogni riga e' una FFT di 1,365 s: la manipolazione del CW e la velocita' dei simboli non si vedono); se le misure non bastano dice che non lo riconosce (`lib/modeGuess.ts`, prove su spettri sintetici).
- Messaggi di Windows prima della finestra (WebView2 mancante, finestra che non si apre): ora anche in olandese e russo (prima ricadevano sull'inglese); `agent::ui_lang8` con le otto lingue, una lingua fuori elenco vale l'inglese (`desktop/src-tauri/src/webview_check.rs`).
- Impostazioni › Modi › WEFAX › Frequenze (nuova pagina): tabella con tutte le frequenze del menu «Stazione e frequenza» (nominativo, luogo, kHz, banda) da cui si cambiano, cancellano e aggiungono, anche in una banda nuova scritta a mano; il menu della pagina WEFAX le mostra raggruppate per banda. Si salvano nella chiave `aurora-wefax-freq` (JSON con versione, letto a prova di dati rotti) che si sincronizza come le altre preferenze; le voci di fabbrica cancellate si nascondono e «Ripristina quelle di fabbrica» riporta tutto com'era. Controlli: 100-30000 kHz, nominativo fino a 24 caratteri, luogo fino a 40, niente doppioni (stessa frequenza e nominativo). La portante resta 1,9 kHz sotto. Guida e traduzioni in otto lingue.
- Impostazioni › Radio, solo PTT su RTS o DTR senza CAT (Les, #117): scegliendo «Nessuno» (che non manda nessun PTT) compare un avviso con il pulsante «Imposta solo PTT (Hamlib · Dummy)» che mette Hamlib con il modello Dummy e il PTT su RTS (o DTR se era scelto); Guida e testi in otto lingue (`CatTab.tsx`, `cat.pttonly.*`).
- Contest, moltiplicatori per modo (ARRL 10 Meter Contest, CW e fonia contati a parte): il motore restituisce i moltiplicatori presi in ogni modo (`molt_per_modo`) e, per ogni valore, i modi dove e' stato preso (`modi` nella griglia); la scheda Statistiche mostra una riga «Molt.: CW 12 · SSB 9» e il suggerimento delle caselle dei moltiplicatori dice i modi. Punteggio e totali non cambiano; negli altri contest i campi nuovi non ci sono.
- Impostazioni › Radio, avviso sulla velocita' delle Icom (W4RHC, IC-7300 MK2, email): l'avviso diceva che la velocita' «deve essere 115200», ma l'IC-7300 MK2 funzionava solo con 19200 fisso e non con «Auto»; ora dice che di solito e' 115200, che l'importante e' che sia uguale al menu della radio, e che con il collegamento funzionante si puo' ignorare (`cat.warn.icomBaud`, otto lingue).

## 0.11.356 - 2026-11-26
- Stabilita' e prestazioni (analisi profonda del 26/11, tre revisori): RBN, la pulizia sopra il tetto toglie prima le voci scadute invece di ordinare 3000 voci a ogni riga e, senza dati per 5 minuti (PC sospeso, NAT), il collegamento riparte; contest, sottrazioni di tempo con `saturating_sub` (l'ora di Windows corretta all'indietro non svuota piu' i doppi e i sentiti); `ALL.TXT` spento, i due elenchi (QSO registrati e note di trasmissione) si svuotano invece di crescere; JT9 e JT65, FFT con pianificatore per thread; cluster, una sola lettura del testo dello spot; interfaccia, impostazioni del cluster con chiave di cache propria (non sfarfalla piu' il pannello), scritture identiche delle preferenze non rimandate al server, un solo intervallo per la pulizia dopo `<RXC>`.

## 0.11.355 - 2026-11-26
- Guida e documentazione riviste: Split in pile-up (regola dell’arresto per risposta ad altri), SSTV Componi e trasmetti (pannello a sinistra, anteprima a destra), riga «DX cambiato» nel registro, prestazioni; nessun cambiamento al programma.

## 0.11.354 - 2026-11-26
- Prestazioni (revisione del 26/11, segue): ricampionatore del motore a fasi precalcolate anche a 44,1 kHz (`resample.rs`, niente seno e coseno per campione); il rivelatore di click dell'analizzatore lavora solo con l'anti-click acceso (`analyzer.rs`); storico delle decodifiche con WAL e `synchronous = NORMAL` (`decode-history`); filtro SSTV calcolato solo nei punti che servono (`mode-sstv/resample.rs`, stessi bit); buffer dei periodi lunghi ridotto a blocchi di un secondo (`slots.rs`). Non fatta la FFT della cascata a 44,1 kHz: sposterebbe le frequenze dei canali.
- Prestazioni (revisione del 26/11): la lista delle decodifiche e' in `memo` (il telefono non la ricalcola piu' a ogni lettura dello S-meter) e la cascata WebGL2/WebGPU smette di ridisegnare a 60 fotogrammi al secondo quando non arrivano righe nuove (`DecodeList.tsx`, `render/webgl2.ts`, `render/webgpu.ts`).
- SSTV, scheda Componi e trasmetti: il pannello a schede (Foto, Ritocchi, Livelli, Modelli) sta a sinistra e l'anteprima a destra (richiesta del proprietario; `sstv.css`, solo sopra gli 820 px). Non visto sullo schermo nei due temi.
- Registro: ogni volta che il DX cambia (doppio clic, DX scritto a mano, Canc DX, coda, sequenza automatica dopo le decodifiche) una riga `DX cambiato: A -> B (causa)` in `aurora.log` (`engine-native/src/tx.rs`, `note_dx_change`), per capire come arriva un DX che l'operatore non ha scelto (caso SV5AZK).
- Finestra RX con decodifica Profonda (Pere EA3CUU, #113): se il messaggio Tx viene sostituito a meta' della stessa trasmissione (decodifica tardiva) resta una riga Tx sola, quella nuova, e non due nello stesso periodo (`state/station.ts`, prova in `station.test.ts`).
- Split acceso (pile-up), il DX che risponde a un altro non ferma piu' la trasmissione (Pere EA3CUU, #113, pacchetto 6CBCB1BA, OH0K): `SeqHaltTxReplyOther` e banda di guardia valgono solo con Split spento; opzione `split_active` in `qso-native` aggiornata dal motore a ogni periodo (`engine-native/src/tx.rs`), prova `dx_answers_someone_else_with_split_keeps_calling`.

## 0.11.353 - 2026-11-25
- Nuovo sistema di controllo radio: Ham Radio Deluxe (HRD Rig Control), sulla porta di rete 7809, richiesto da un utente; non ancora provato con HRD vero. In Impostazioni › Stazione › Radio: Indirizzo, Porta e Radio (facoltativo); il PTT usa il pulsante TX di HRD, senza misuratori e senza accensione e spegnimento. Testi in tutte le lingue, Guida e `docs/cat-radio.md`.
- SSTV in ricezione, scheda e schermo come in trasmissione (richiesta del proprietario, 2026-11-25): lo schermo dell'immagine ha la stessa larghezza della tavola di «Componi e trasmetti» (`--sstv-art-w`), la scheda laterale ha le stesse misure del suo pannello (320-440 px) ed e' alta quanto il suo contenuto (`align-self: start`), non piu' fino in fondo (`sstv.css`, prova `sstvLayout.test.ts`). Da guardare a schermo nei due temi.
- SSTV, bollino «Ricezione in corso» con la radio spenta: se il livello d'ingresso e' al minimo (-95 dB o meno, silenzio digitale) il bollino non dice piu' «Ricezione in corso» e resta «In ascolto» (`SstvPage.tsx`, `SILENT_LEVEL_DB`). Con rumore a livelli minimi il decodificatore non parte da solo (prova `a_silent_input_does_not_start_an_image`); se capita ancora, serve il pacchetto subito dopo.

## 0.11.352 - 2026-11-25
- Contest, elenchi dei domini `.dom` dagli elenchi ufficiali: UBA DX CW e SSB (83 sezioni UBA, `dati/sezioni.dom`), EUDX (275 regioni UE, `dati/regioni.dom`) e REF Contest CW (dipartimenti francesi e prefissi d'oltremare, `dati/dipartimenti.dom`; il regolamento chiede il numero ma non lo elenca: dipartimenti standard francesi). Dichiarati in `contest.toml` con `elenco` e `dominio`. SP DX RTTY (powiat) non fatto: l'elenco ufficiale del PKRVG risponde 404. Gli altri contest della cartella non hanno un dominio nello scambio.

- Potenza RF della radio, ripristino alla chiusura (Pascal F4LHL, IC-7610): Aurora rimette a ogni collegamento la potenza ricordata con i pulsanti PWR − e + (nel suo caso 70%, da 100 W a 65 W) e alla chiusura non riportava quella che la radio aveva. Ora, con «Alla chiusura riporta la radio com'era prima» (acceso), la chiusura riporta anche la potenza RF di prima (`extras::restore_original_power`, `HamlibRig::restore_original_power`, `CatService::restore_original_if_chosen`); prova `the_power_the_radio_had_comes_back_at_the_end`. Per non far toccare la potenza all'avvio: cancellare `potenza-rf.txt` nella cartella dati.

## 0.11.351 - 2026-11-25
- Automazione e «Rispondi a tutti», QSO non registrati (#107, Ruben EA5BZ): quando Aurora chiama un'altra stazione, l'Automazione risponde a un nuovo CQ mentre il periodo si sta ancora decodificando; il comando `Reply` cambiava il DX prima che la sequenza elaborasse l'RR73 del QSO in corso, e quel QSO non si registrava mai (4 QSO su 40 risposte automatiche). Ora il motore tiene da parte `Reply` e `QueueReply` fino a dopo i decode del periodo (`engine-native/src/lib.rs`) e, se il DX in corso ha gia' chiuso il QSO (RRR, RR73 o 73), lo registra prima di cambiare stazione (`Sequencer::log_if_closed`, usato in `TxDriver::handle`). Prova `a_reply_deferred_after_the_rr73_logs_the_qso_and_then_calls_the_new_station`.

## 0.11.350 - 2026-11-25
- macOS, interfaccia che non partiva su Monterey (#108, Rob): il Safari del sistema (prima del 16.4) non capisce le espressioni regolari con lookbehind `(?<=` e `(?<!` e bloccava il caricamento («L'interfaccia di Aurora non e' partita»). Tolte da `spotSplit.ts` e `UpdatePoster.tsx`, traguardo di compilazione `safari14` in `vite.config.ts`, prova `safariSyntax.test.ts` che vieta di rimetterle. Non provato su un Mac vero.
- Linux, AppImage (#111): elenco radio Hamlib vuoto e «rigctld si e' fermato: symbol lookup error, undefined symbol rig_powerstat» sui rapporti: dentro l'AppImage `AppRun` mette le librerie incluse (Hamlib 4.4) in `LD_LIBRARY_PATH` e un `rigctl`/`rigctld` di sistema piu' nuovo le ereditava. Ora per i programmi di Hamlib (`rigctl`, `rigctld`, `rotctl`, `rotctld`) si tolgono le cartelle dell'AppImage dall'ambiente (`without_appdir_libs`, `clean_loader_env` in `hamlib.rs`, prova `the_appimage_library_folders_are_not_passed_to_the_system_hamlib`).
- Windows, pacchetti «crash» falsi (rapporti dell'installazione di F4LHL): `reg delete` dell'avvio automatico dell'agente scriveva «Impossibile trovare la chiave del Registro» sull'errore standard di Aurora, cioe' in `crash/stderr.log`, che al riavvio sembrava un arresto improvviso e mandava un pacchetto «crash» a ogni avvio (`desktop/src-tauri/src/lib.rs`: stdout/stderr del comando a null).
- Ricezione CW (#110, ON7KEC): la finestra del testo non va piu' a capo dopo 1,5 s di pausa (ogni parola finiva su una riga sua) ma dopo 5 s; negli altri modi resta 1,5 s. Dalla sua registrazione: il testo definitivo esce una parola alla volta con pause di 1,0-1,7 s e 5 s fra due chiamate (`RX_GAP_CW_MS` in `lib/digiBus.ts`, prova in `digiBus.test.ts`).
- Finestra di ricezione, righe Tx raggruppate (#92, Pere EA3CUU): le mie trasmissioni uguali si raggruppano in «×N» solo se fra una e l'altra non c'e' una risposta a me; prima, con un R-18 prima e uno dopo l'RRR del DX, restava visibile solo il secondo (l'ora faceva sembrare che il DX rispondesse prima di ricevere). Il motore era giusto: la ritrasmissione dopo la decodifica tardiva c'e' gia' (`tx.rs`, `port.replace`). Prova in `DecodeList.test.tsx`.

## 0.11.349 - 2026-11-25
- Linux, pacchetti per ARM a 64 bit (aarch64, Raspberry Pi 4 e 5): `.github/workflows/linux.yml` compila ora anche su un computer ARM di GitHub (`ubuntu-22.04-arm`) e allega `Aurora-Linux-aarch64.AppImage`, `Aurora-Linux-arm64.deb` e `SHA256SUMS-linux-arm64.txt`. Nuovo e non provato su una Raspberry vera (ne' la velocita' di decodifica); se la compilazione ARM fallisce non ferma quella x86_64.
- RTTY, scelta «Diddle in attesa» (richiesta di Greg, #105): acceso di base (come prima). Il tasto RX/TX in basso (o Pausa) mette in trasmissione anche con la casella vuota e ci resta finche' non si preme di nuovo; in attesa del testo Aurora manda il diddle (LTRS di riposo, come MMTTY e fldigi). Spento manda il solo tono di riposo. Si cambia nelle Impostazioni del modo, nella finestra «Impostazioni RTTY» e nel menu del modo (`rtty_diddle`, `TxModulator::with_diddle`). Prova in `tx_stream.rs`; testo con la spiegazione in 6 lingue + nl/ru.
- CW, nuova uscita «TCI (CWX della radio)» (richiesta di Greg, #106): il testo delle macro e della finestra di trasmissione va al CWX della radio con il comando TCI `cw_macros` (Flex, ExpertSDR), con velocita' da `cw_macros_speed`/`cw_keyer_speed` e Esc con `cw_macros_stop`. Aurora tiene il testo in coda e lo passa a pochi caratteri alla volta, in anticipo di 1,5 s sul tempo stimato dalla velocita' (il TCI non dice quando un carattere esce), cosi' Backspace e l'eco seguono. Moduli: `rig-control/src/tci.rs`, `mode-digi/src/service/tcicw.rs`; prove con una radio finta. Non provato con una radio vera.
- Impostazioni, pagina «Sostieni Aurora»: aggiunta in piccolo la nota «donazione libera e volontaria, senza alcuna contropartita in beni o servizi» in 6 lingue + nl/ru.

## 0.11.348 - 2026-11-24
- SSTV, miniature Ricevute e Trasmesse: le frecce di scorrimento spente non occupano piu' il lato sinistro, cosi' le immagini partono dal bordo (si vedono solo se c'e' qualcosa da scorrere). Prova in `sstvLayout.test.ts`; non visto a schermo.
- SSTV, pagina in ricezione con il Log QSO: il riquadro del log sta subito accanto all'immagine e non piu' lontano, all'estremo destro (la colonna dell'immagine ha una larghezza massima di 46 rem, come lo schermo a 4:3). Prova in `sstvLayout.test.ts`; non visto a schermo.
- DX Cluster, scelta «Apri la pagina del modo» (richiesta di Greg, #105): spenta di base. Accesa, un clic su uno spot porta alla pagina del suo modo: CW, RTTY e PSK nella pagina dei modi testuali, FT8 e FT4 nella pagina principale (anche da quella dei modi testuali); SSB e gli altri modi spostano solo la frequenza. Spenta, tutto come prima (il CW sposta solo la frequenza, cosi' il doppio clic sulle DXpedition resta lo Split DX). Si ricorda nel browser. Prova in `spotOptions.test.ts`.
- Linux, il pacchetto .deb si chiama «aurora-multimode» (issue #99): «aurora» e' anche il programma degli inverter solari dei repository di Linux Mint, e il gestore dei pacchetti scambiava i due. Il passo «AppImage e .deb» del workflow `linux.yml` cambia il nome del pacchetto nel `.deb` gia' fatto e aggiunge `Conflicts: aurora` e `Replaces: aurora`, cosi' un vecchio pacchetto «aurora» si toglie da solo all'aggiornamento; le cartelle in `/usr/lib/Aurora` non cambiano (Hamlib le cerca li'). Non provato (serve Linux): se il cambio non riesce il `.deb` resta com'era. Il file continua a chiamarsi `Aurora-Linux-amd64.deb`.

## 0.11.347 - 2026-11-24
- Linux e macOS: la compilazione della 0.11.346 falliva (`getrandom` dichiarato solo per Windows in `remote-api`), quindi la 0.11.346 ha solo l'installatore di Windows. La 0.11.347 e' uguale alla 0.11.346 con la dipendenza corretta e ha di nuovo AppImage, `.deb` e `.dmg`.
- SSTV, pagina in ricezione: lo schermo dell'immagine non si allunga piu' su tutta la colonna, resta a 4:3 con una larghezza massima di 46 rem (segnalazione del proprietario). Prova in `sstvLayout.test.ts`.

## 0.11.346 - 2026-11-24
- Hound, QSO non registrato all'RR73 della Fox (issue #103, AB7R): la riga DXpedition `IU3ABC RR73; W9XYZ <KH1/KH7Z> -08` veniva letta come testo libero, quindi il QSO non si chiudeva e Aurora continuava a mandare R+rapporto. Ora la riga vale due messaggi diretti (`IU3ABC KH1/KH7Z RR73` e `W9XYZ KH1/KH7Z -08`, `message::split_fox`): in Hound il QSO va a log e la trasmissione si ferma; se la Fox manda il rapporto a noi come secondo Hound, vale come Tx2. Prova automatica `a_hound_logs_the_qso_when_the_fox_sends_the_combined_rr73` (fallisce senza la correzione).
- DX Cluster, nuovo filtro «Senza skimmer» (richiesta del proprietario): nasconde in blocco gli spot mandati dagli skimmer automatici (nominativo del segnalatore che finisce con `-#`, Reverse Beacon Network). Spento di base, si ricorda come gli altri filtri, vale anche per gli ultimi spot del telefono. Prova `hideSkimmers` in `cluster.test.ts`.
- Trasmissione ferma da sola, ora si vede perche' (richiesta di Pere, #92): quando Aurora smette di trasmettere senza che tu prema STOP compare per due minuti un avviso nel pannello Tx con il motivo (il DX ha risposto a un'altra stazione, timer di sicurezza scaduto, niente piu' da trasmettere, «1 QSO», QSO finito) e il nominativo; Abilita Tx lo toglie. Nuovo `TxAlertKind::TxStopped`; prova `the_reason_for_an_automatic_stop_is_shown_as_an_alert`.

## 0.11.345 - 2026-11-24
- SSTV, pagina in ricezione (richiesta di Luc, #102): le informazioni (modo, nominativo FSK ID, riga, sincronismo, livello, sintonia, pulsanti) stanno ora a sinistra e l'immagine ricevuta grande al centro (con il registro del QSO, a destra); con una colonna sola (finestra sotto gli 820 px) l'immagine sta sopra. Solo disposizione, niente cambia nella ricezione. Provato nel browser (finestra larga e stretta) e con `sstvLayout.test.ts`.
- Finestra RX e Attivita' di banda (FT8): su un PC lento, con la decodifica «Profonda» (3-8 s per periodo), la prima riga «Tx» del QSO compariva dopo la risposta che la segue (Pere, #92: con «Normal» era giusto). Causa: la riga Tx prendeva l'ora dal browser nel momento in cui elaborava lo stato, in ritardo se il PC e' occupato a decodificare, mentre i messaggi ricevuti hanno l'ora del periodo scritta dal motore. Ora il motore scrive nello stato l'inizio del periodo in cui trasmette (`tx_slot_ms`, `StationStatus`) e la pagina usa quello (il vecchio calcolo resta come ripiego per un motore vecchio). Prove `the_status_carries_the_tx_period_start_only_while_transmitting` e due in `station.test.ts`.

## 0.11.344 - 2026-11-24
- CQ WW 160 m: nuova cartella «CQ WW 160 Meter Contest SSB» dal regolamento ufficiale (27 febbraio - 1 marzo 2026; il vecchio contest CW e SSB valeva per tutti e due i weekend, la cartella CW lo copriva solo in CW); in entrambe i moltiplicatori contano anche le entita' WAE (IT9, GM/s, IG9, TA1, 4U1V) con uno script, come negli altri contest europei: K1ABC con IT9ABC passa da 472 a 621 nella prova. Limite: l'elenco WAE del regolamento non e' stato confrontato voce per voce con il database dei paesi.
- Dalla revisione del codice, altri tre difetti: l'uscita audio persa (TCI senza SDR, scheda USB staccata) non arrivava mai allo scheduler della trasmissione, perche' lo strato `SwitchableSink` non inoltrava `has_failed`: il PTT restava acceso fino a fine onda piu' coda e l'errore diceva «oltre la durata prevista» invece di «uscita audio persa» (prova `a_lost_output_is_seen_through_the_switchable_sink`); la pagina principale (`Live.tsx`) chiamava tre hook dopo i `return` anticipati della finestra staccata e della vista compatta, quindi una finestra che scendeva sotto i 768 px (o un tablet che ruotava) faceva lanciare a React «Rendered fewer hooks» e comparire la pagina d'errore (hook spostati prima, prova in `liveOrder.test.ts`); il cursore «Lvl TX» non seguiva piu' il motore se il cambio (per esempio un cambio banda con livello per banda) arrivava entro i 2,5 s dal rilascio: ora si rilegge a fine finestra.
- Dalla revisione dei contest in cartella: `<MYSECT>` e lo scambio nel log tornano a valere anche nei contest che hanno un campo proprio da mandare ma nessun moltiplicatore sullo scambio (zona dell'Alessandro Volta, sezione dell'ARRL Field Day, riferimento IOTA, nome e augurio del SARTG New Year, IPA): il controllo guarda ora anche i campi di testo dello scambio inviato; il campo «La mia sezione / stato / club» accetta 20 caratteri (prima 8: «MARIO BUON ANNO» si fermava a «MARIO BU»); le macro «Prev Nr» dell'UK/EI DX non mandano piu' il distretto due volte; l'ARRL Field Day ammette tutte le bande dai 50 MHz ai 24 GHz; date esplicite 2028-2030 per il CQ WW WPX CW (la regola del quinto weekend sbagliava negli anni con quattro weekend pieni); `nItems` del WPX SSB (le macro F9-F12 non si leggevano); tolta l'email personale del manager dell'EA RTTY dal regolamento.
- Hamlib, radio rimasta o tornata in trasmissione da sola (Pere, TS-850 con seriale USB, #92, pacchetto 2948CDCC: 3,5 s dopo il nostro `T 0` la radio risultava in TX e ci e' rimasta per piu' di 80 s; nessuno la spegneva e, vedendo il PTT acceso, Aurora non decodificava piu'): se entro 30 s da una nostra trasmissione la radio dice «in trasmissione» senza che Aurora l'abbia accesa, dopo due letture si rimanda `T 0`, al massimo tre volte per episodio, con un avviso nel registro; un PTT acceso a mano fuori da quella finestra non si tocca, e un PTT tenuto da un filo RTS/DTR non lo spegne il CAT. Prove `a_radio_that_goes_back_to_transmit_after_our_ptt_off_gets_another_t0` e `a_ptt_that_nobody_here_turned_on_is_left_alone`.
- Avvio di Aurora: l'attesa che la porta si liberi dopo aver chiuso un Aurora vecchio ha un tetto di sei secondi veri (prima era sul numero dei controlli, e ognuno lancia `netstat`: fino a 26 s con la finestra non ancora creata) e `evict_answering` non insiste oltre i dieci secondi. Prova `it_gives_up_after_the_time_even_when_every_check_is_slow`.
- Dalla revisione del codice, elenco dei contest e dintorni: la scheda «Beta contest» si apre su quella del contest attivo anche se l'elenco arriva dopo, cambiando scheda la riga scelta si azzera (prima Modifica, Elimina e Seleziona potevano agire su una riga nascosta) e un contest aggiunto o importato porta alla sua scheda; un `.contest` personalizzato con il vecchio nome (alias) di una cartella non compare piu' in due righe; il convertitore dei contest (`converti_contest`) segna `beta` e toglie lo scambio fisso; tolto il «Mongolian DX Contest RTTY» rimesso per errore (era una copia dell'OK DX RTTY, sparito dall'elenco nelle installazioni nuove); `<MYSECT>` nelle macro segue lo stesso controllo dello scambio che va nel log; gli spot nascosti del proprio nominativo non fanno piu' tornare in cima la lista del cluster, non si precaricano e non riempiono i «5 ultimi spot» del telefono; il messaggio d'errore del menu Ingresso audio e' tradotto.
- «Rimanda i QSO persi», recupero dal database di Log4OM, dalla revisione del codice: (1) i QSO PSK31, PSK63 e Contestia non risultano piu' «mancanti» a ogni riapertura di Log4OM (il confronto dei modi ora e' per famiglia ADIF: Aurora scrive `PSK31`, l'ADIF e' `PSK` + sottomodo); (2) non si rimandano piu' i QSO ricevuti da altri programmi di log (`source` non vuoto); (3) i QSO recuperati portano anche nome, QTH, commento, stato e scambio; (4) con piu' di un destinatario con «Rimanda» il confronto non parte (non si sa a quale log appartiene e gli altri riceverebbero doppioni); (5) se il database di Log4OM e' occupato il confronto si riprova (al massimo quattro volte) invece di essere dato per fatto; (6) al massimo 200 QSO per volta. Prove in `log4om.rs`, `logbook.rs` e `waiting.rs`.
- Contest: chi aggiorna da una versione precedente alla 0.11.341 aveva le copie vecchie dei `.contest` considerate «personalizzate» (il segno `m_bBeta` e lo scambio fisso tolto cambiavano i file distribuiti), quindi le cartelle verificate non le sostituivano e comparivano due righe per lo stesso contest, tutte fra gli «ufficiali»; ora il segno Beta e il numero da mandare non contano nel confronto e la copia vecchia di un contest ancora Beta passa alla scheda Beta. Prova `una_copia_vecchia_resta_intatta_con_il_segno_beta...` in `cartelle.rs`.
- SSTV, sintonia a mano: spostando il cursore dopo un segnale interrotto il ridisegno rendeva rumore le righe senza segnale e allungava l'immagine salvata (fino al 77 % invece del 50 %); ora ridisegna solo le righe lette davvero, come la chiusura. Prova `tuning_by_hand_does_not_redraw_the_lines_without_signal`.

## 0.11.343 - 2026-11-24
- Undici contest in formato cartella dai regolamenti ufficiali letti il 2026-11-24, fra i «Contest ufficiali» (ora 54): ARI International DX (CW, SSB e RTTY, con le 107 province), UBA Spring 80 m CW e SSB e 2 m, RSGB 80 m Club Championship CW e SSB, RSGB 1.8 MHz, HA-DX, Holyland DX (501 aree), IPA, ARRL Field Day. Da verificare: nomi Cabrillo (UBA Spring e IPA vuoti, HA-DX e Field Day da confermare), date 2027 calcolate, bonus e moltiplicatore di potenza del Field Day non calcolabili dal log, segmenti di frequenza dell'IPA, IG9 trattata come Italia nell'ARI. Non convertiti: RSGB 80 m Data, RSGB 1.8 MHz Club Calls, UBA Spring 6 m, Fieldday Contest e IARU Region 1 Field Day (restano file).
- Pannello «Attivita' di banda» staccato in una finestra propria: l'interfaccia non partiva con «L'interfaccia di Aurora non e' partita ... Cannot access 'Re' before initialization» (Luc, #100). `tagFilterOn` era dichiarato in `Live.tsx` dopo il `return` anticipato che disegna il pannello staccato, quindi era ancora «non inizializzato»; ora e' dichiarato prima di `renderPanel` (difetto presente dal filtro delle novita' del 2026-11-09). Prova in `liveOrder.test.ts`.
- Dieci contest CW e fonia in formato cartella dai regolamenti ufficiali letti il 2026-11-24, fra i «Contest ufficiali»: Stew Perry Topband Distance Challenge (stesso punteggio del vecchio, edizioni 2026: 14 marzo, 20 giugno, 17 ottobre, 26 dicembre), OK-OM DX CW e SSB (165 distretti), Japan International DX CW e SSB (prefetture), RSGB IOTA, Scandinavian Activity CW e SSB, UK/EI DX CW e SSB (155 distretti). Da verificare: nomi Cabrillo (STEW-PERRY, OK-OM-DX, UK/EI vuoto, JIDX fonia: nel core `JIDX-PHONE` invece di `JIDX-PH`), date 2027-2028 calcolate, doppi non definiti dai regolamenti di IOTA, SAC e UK/EI, JA-JD1 nel JIDX, paese proprio come moltiplicatore nell'OK-OM.
- FT8, falsi messaggi a radio spenta: il filtro che scarta i messaggi dubbi (deboli, DT fuori misura) senza nessun nominativo conosciuto, gia' attivo per i contest tipo RTTY Roundup (`i3 = 3`), vale ora anche per i messaggi EU VHF (`i3 = 2`, nominativi con /P) quando l'elenco dei nominativi conosciuti c'e': non compare piu' «UD3DJF/P D05ULI/P R GI67» a -23 dB senza radio accesa. Prova in `filters.rs`.
- Sette contest CW (e fonia dello stesso weekend) in formato cartella dai regolamenti ufficiali letti il 2026-11-24, fra i «Contest ufficiali»: CQ WW WPX CW e SSB, CQ WW 160 m CW, IARU HF World Championship, All Asian DX CW e SSB, Russian DX (con le 91 regioni). Da verificare: date 2027 e quelle All Asian calcolate, nomi Cabrillo (AADX-CW, AADX-SSB, IARU-HF), sigle di stati e province del 160 m, trattamento di IT9, /MM nel WPX, penalita' NIL e regola dei 10 minuti non coperte dal motore. Macro dell'Alessandro Volta: il «-15» fisso dopo il numero precedente diventa `<MYSECT>`.

## 0.11.342 - 2026-11-24
- Altri due contest RTTY in formato cartella dai regolamenti ufficiali (2026-11-24), fra i «Contest ufficiali»: Mexican RTTY International (FMRE, 28a edizione 7-8 febbraio 2026) e YB DX RTTY (Indonesia, 14 marzo 2026). Non creati perche' non piu' organizzati o senza regolamento recente: DL-DX RTTY (ultima traccia 2003), IGRY WW RTTY (nessuna fonte), Aegean RTTY (sospeso dopo nove edizioni), SCC RTTY Championship (regolamento del 2017); restano fra i «Beta contest». Da verificare: nomi Cabrillo `XE-RTTY` e `YB-DX-RTTY`, doppio per banda del Mexican, prefisso `YB1AR/2` letto dal motore come YB1 (nel regolamento e' YB2).
- Altri quattro contest RTTY in formato cartella dai regolamenti ufficiali letti il 2026-11-24, fra i «Contest ufficiali»: EA RTTY (URE), SP DX RTTY (PK RVG), JARTS WW RTTY (ora JARL World Wide RTTY) e SARTG New Year RTTY, con punteggio, moltiplicatori e prove automatiche. Non creati perche' senza regolamento recente: Russian Radio WW RTTY (ultimo del 2017) e Open Ukraine RTTY Championship (solo una pagina del 2001); restano fra i «Beta contest». Da verificare: sigle delle province dell'EA, powiat dello SP DX (il PDF non letto), nomi Cabrillo di SP DX e JARTS, somma delle bande del JARTS.
- Sette contest RTTY in formato cartella, scritti dai regolamenti ufficiali letti il 2026-11-24 (con punteggio, moltiplicatori, bande e prove automatiche): CQ WPX RTTY, BARTG HF RTTY, BARTG Sprint e Sprint 75, Alessandro Volta RTTY DX, SARTG WW RTTY, OK DX RTTY; sostituiscono le vecchie schede omonime e passano fra i «Contest ufficiali». Non letti sul regolamento di quest'anno (da verificare): date BARTG HF 2026, Sprint 75 2026 e WPX 2027; nomi Cabrillo BARTG; limiti di frequenza BARTG, regola dei 3 log di Volta e OK DX.
- Macro dei contest: nuovo token `<MYSECT>` (la propria sezione, stato, club o zona, come scritta nella scheda del contest, in «La mia sezione / stato / club»), cosi' lo scambio con numero e zona (Alessandro Volta) non ha piu' la zona 15 fissa dentro la macro ma quella della scheda.
- Elenco dei contest: due schede, «Contest ufficiali» (i 13 in formato cartella, scritti dai regolamenti ufficiali) e «Beta contest» (gli altri, importati dalle vecchie schede e non ancora verificati), quest'ultima in giallo con un avviso; le linguette per modo valgono dentro ciascuna. Nuovo campo `m_bBeta=1` nei `.contest` distribuiti (i contest creati o importati dall'utente restano ufficiali). Prova in `ContestListDialog.test.tsx`.
- Contest dei modi testuali: rimessi fra quelli distribuiti 20 contest RTTY e CW che erano stati tolti perche' non piu' organizzati (10-Meter RTTY, Aegean RTTY, CBNR CW, CQ BDM RTTY WW, Croatian CW, DL DX RTTY, DMC RTTY, DRCG WW RTTY, Jakarta RTTY, Mongolian DX CW-SSB e RTTY, RTTYOPS WW DX, SCC RTTY Championship, TARA Melee, Skirmish, Grid Dip e Rumble, Taras 200, Ukrainian DX Classic RTTY, Ukrainian RTTY Championship), con le loro macro e senza valori personali nello scambio da mandare. Richiesta del proprietario, 2026-11-24.

## 0.11.341 - 2026-11-24
- Contest che chiedono la propria zona CQ nello scambio (CQ WW; segnalazione di Luc, #98): la finestra del contest mostra il campo «La mia zona CQ» (stesso valore di «Numero da mandare») con il suggerimento di scriverla li' (per esempio 15), al posto di «si manda il numero progressivo»; nella Guida si dice che ogni contest prende i dati dalla propria scheda. Dai `.contest` distribuiti sono stati tolti i valori fissi dell'altro operatore rimasti come scambio da mandare (zona 14, 27, 50, 62, 05, 001, un locator, sigle di club), cosi' un contest non manda piu' di nascosto lo scambio di un altro. Prova `mandaZonaCq` in `contestVoci.test.ts`.

## 0.11.340 - 2026-11-24
- Cursore «Lvl TX»: non appare piu' il simbolo di divieto trascinandolo (il browser iniziava un trascinamento nativo dell'elemento: ora selezione e trascinamento sono disattivati sul cursore) e dopo il rilascio una lettura vecchia del motore non lo riporta piu' indietro per 2,5 secondi (la scrittura e la lettura periodica ogni 2 s si incrociavano e il cursore sembrava poco reattivo).
## 0.11.339 - 2026-11-23
- «Rimanda i QSO persi», recupero dal database di Log4OM: quando il log si riapre (la porta passa da chiusa ad aperta, o Aurora parte con il log gia' aperto) Aurora confronta i QSO degli ultimi sette giorni con il database di Log4OM, se e' noto, e manda da sola quelli che mancano, senza doppioni; si fa una volta sola per apertura e non dopo un rinvio della coda. Cosi' si recuperano anche i QSO persi prima, per esempio perche' un altro programma teneva occupata la porta del log a log chiuso (caso di Log4OM sulla 2237 con un connettore che ascoltava la stessa porta): Aurora vedeva la porta aperta e mandava i QSO senza trattenerli. Prove `the_reconcile_*` e `udp_records_since_gives_each_qso_with_its_key`. Il test `a_broken_target_is_counted_and_does_not_stop_the_others` ora usa un percorso valido su ogni sistema (su Windows scriveva davvero in `C:\non\esiste\...`).
- Aggiornamento di Aurora: dopo aver chiuso l'Aurora rimasto acceso il nuovo programma non aspetta piu' 0,8 secondi fissi ma che la porta 8787 sia libera (fino a 6 secondi). Prima, se il vecchio processo ci metteva di piu' a sparire, il primo avvio dopo l'aggiornamento falliva con «la porta 8787 e' gia' usata da aurora-desktop» e il secondo riusciva (pacchetto di crash 7F5DF751, 0.11.338, FTDX-10). Prove `it_waits_until_the_port_is_free_and_not_longer` e `it_gives_up_after_the_attempts`.
- DX Cluster (pannello): gli spot del proprio nominativo sono nascosti di base (quando si trasmette, decine di skimmer della Reverse Beacon Network, con nominativo che finisce in `-#`, decodificano il segnale e il pannello si riempiva di righe con se' stessi come DX); il nuovo pulsante «I miei spot» nei filtri li mostra. Passando il mouse sul nominativo di uno skimmer compare la spiegazione (che e' un ricevitore automatico). Provate `withoutOwnSpots` e `isSkimmer`.
## 0.11.338 - 2026-11-23
- Hamlib, PTT «dati» (pd0jor, Kenwood TS-890S, #96): nuova casella «PTT «dati»: trasmetti con l'audio posteriore/USB della radio» in Impostazioni › Radio (spenta di base, solo Hamlib, `ptt_data`). Acceso, il PTT parte con `T 3` (`RIG_PTT_ON_DATA`) invece di `T 1`, come fa WSJT-X con «Rear/Data». Verificato nella libreria Hamlib 4.7.2 inclusa (Ghidra): il TS-890S e' di tipo PTT mic/dati, `T 1` manda `TX;` (microfono) e `T 3` manda `TX1;` (dati). Prova con rigctld simulato; con la radio vera la prova e' di pd0jor. Guida e traduzioni nelle otto lingue.
- Uscita audio TCI o Cat4OM senza nessuno che tira i campioni (nessun TCI collegato, SDR chiusa): lo stop non aspetta piu' la discesa, che non sarebbe mai arrivata, e l'uscita non resta «in riproduzione» per sempre. Prima, con l'uscita TCI rimasta scelta e un CAT diverso (Hamlib), ogni trasmissione falliva con «riproduzione oltre la durata prevista (14.9 s invece di 12.6 s, 48000 Hz)» e la scheda audio scelta dopo (anche quella della radio) non prendeva mai il posto: niente audio in uscita (pd0jor, TS-890S, #96, pacchetto 07916C85). Prova `stop_without_a_server_pulling_ends_at_once`.
- SSTV, ricezione a «Dimensione reale»: l'immagine sta al centro della colonna del visore invece che nell'angolo a sinistra (richiesta di Luc, #93).
- Modi testuali (CW, PSK, RTTY, Olivia, SSTV...): nuovo sottomenu «Ingresso audio» nel menu Configura, con il predefinito del sistema e le schede rilevate (la scelta in uso e' spuntata), per passare in fretta da un ingresso all'altro (per esempio dall'audio della radio a una linea virtuale con un ricevitore SDR) senza aprire le Impostazioni (richiesta di Luc, #95). Cambia lo stesso valore di Impostazioni › Audio. Sei lingue piu' olandese e russo; prova automatica sul riconoscimento della voce spuntata.
- SSTV, ricezione: con un'interruzione del segnale piu' lunga di 6 secondi (evanescenza, disturbo) l'immagine si chiudeva e al ritorno del segnale ne ripartiva una nuova dall'alto del visore (segnalazione di ON7KEC, #93). Ora un'interruzione fino a 30 secondi non chiude l'immagine: le righe di quel tratto restano nere e quelle dopo vanno al loro posto, come in MMSSTV; verso la fine dell'immagine (dal 90 %) bastano ancora 6 secondi per chiuderla e salvarla. Provato con una prova automatica (14 secondi di silenzio in un Martin 1: prima due immagini, ora una sola). Un segnale che finisce a meta' immagine si salva solo fino all'ultima riga letta davvero (senza la coda nera dei 30 secondi di attesa e senza dirla completa): prova `a_signal_that_stops_halfway_is_saved_without_the_black_tail`.

## 0.11.337 - 2026-11-23
- Modi testuali (CW, PSK, RTTY, Olivia...) con l'uscita audio TCI o Cat4OM: la trasmissione falliva subito con «questa uscita audio non accoda campioni» (146 segnalazioni da 3 installazioni sulla 0.11.336). Il tratto di uscita verso il CAT non passava `append` e `consumed` all'uscita vera. Corretto leggendo il codice, senza una prova automatica (serve un servizio CAT vero per costruirlo): da provare con una SDR via TCI.

- SSTV, ricezione: nuovo pulsante «Dimensione reale» accanto a «Originale / Pulita» (richiesta di Luc, #93): mostra l'immagine alla grandezza vera (320x256 e simili) come i programmi SSTV classici, invece di ingrandirla fino a riempire la finestra; la scelta si ricorda. Il visore di base resta com'era.

- Cascata dei modi testuali (CW, PSK, RTTY), richiesta di fetuso (#94): in Impostazioni › Aspetto e avvisi › Cascata un nuovo gruppo «Cascata dei modi testuali» permette di scegliere la palette (la «Classica» di sempre o una di quelle di JTDX), il guadagno e lo zero, per far risaltare il segnale ricevuto; valgono solo per quella cascata e non toccano quella dell'FT8. Di fabbrica resta com'era. Spiegato nella Guida, in sei lingue piu' olandese e russo.

## 0.11.336 - 2026-11-23
- FT8, ritrasmissione: quando la decodifica tardiva cambia solo il numero del rapporto (R-15 diventa R-16) il messaggio gia' in onda non si interrompe piu' per sostituirlo a meta' (un corrispondente debole non lo decodificava: segnalazione di EA3CUU, #92); il nuovo parte al periodo dopo. Il cambio di tipo di messaggio (Tx1 che diventa Tx3) resta come prima.

- Tune, come WSJT-X 3.3.0-beta8: con la portante di Tune accesa Abilita Tx non si accende e nessuna trasmissione parte (prima il livello di uscita tornava normale con la portante ancora accesa e la trasmissione non partiva); Wait and Reply/Call/Pounce non reagiscono finche' il Tune non si spegne.

- Battito minimo sempre acceso: l'anonimo «sono aperta» (codice casuale dell'installazione, versione e livello d'uso, senza nominativo ne' dati del computer) parte ogni circa 40 minuti anche con «Invia statistiche» spento, per contare le installazioni vive; e' dichiarato sotto la casella, nella Guida, nel README e in `docs/privacy.md`. Le statistiche complete (conteggio giornaliero con tipo di computer) restano facoltative.

- Fox/Hound, `AnnotationInfo` (UDP tipo 16) come WSJT-X 3.3.0-beta8: il nominativo speciale `CLEARALL!` svuota la tabella dei valori; un messaggio senza valore dato non fa niente (prima toglieva il nominativo: si toglie con il valore `0xffffffff`).

- Lettura dei file ADIF resistente ai campi rovinati (come il log di WSJT-X 3.3.0-beta8): una lunghezza oltre la fine del file, che ingoia un `<EOR>` o che taglia una parola rende inutilizzabile solo quel campo, non il resto del log (prima una lunghezza oltre la fine fermava tutta la lettura, e una troppo corta dava un nominativo tagliato); un descrittore non chiuso o un `<` spurio perdono solo il proprio campo; un secondo `CALL` nello stesso record non mescola i campi di due contatti; di un campo ripetuto vale il primo; le lunghezze contate in caratteri (accenti) si leggono; la coda di un file senza `<EOR>` non si fonde piu' col file dopo.

- JT65, decodificatore Reed-Solomon: le cancellazioni non valide (piu' di 51, o una posizione fuori dalla parola di 63 simboli) si rifiutano senza toccare i dati, come WSJT-X 3.3.0-beta8; prima una posizione fuori campo andava in underflow (panico in debug, risultato casuale in release). I chiamanti interni passano sempre indici validi: e' una protezione.

- Wait, limiti e armamento come WSJT-X 3.3.0-beta8: uno STOP, un altro DX scelto a mano o un cambio di banda azzerano il limite di 6,2 periodi di Wait and Call (prima il limite del tentativo vecchio spegneva il QSO nuovo); spegnere Wait features disarma Wait and Pounce e riaccendendolo non si riarma da solo; in MSK144 una risposta diretta del DX disarma Wait and Call.

- Wait and Reply / Wait and Call, come WSJT-X 3.3.0-beta8: un `RR73` del DX diretto a me fa riprendere il QSO (prima si scartava insieme ai 73); Wait and Call scatta con ogni CQ del DX (`CQ EU`, `CQ TEST`, non solo `CQ` e `CQ DX`), non scatta piu' su un 73/RR73 diretto a me (il QSO e' chiuso: prima si richiamava il DX) e il confronto dei nominativi ignora `/P` e i prefissi. I campi del messaggio si leggono per parole, non piu' con `contains("73 ")`.

- FT8, sottrazione piu' veloce: il passa-basso della sottrazione (coseno quadro) si calcola con somme scorrevoli invece delle due FFT da 180000 punti, come ha fatto WSJT-X 3.3.0-beta8 (stessa idea, scritta da capo: il peso e' una costante piu' un coseno). Provato contro la somma diretta e contro il vecchio filtro per FFT; il filtro del Modo SWL resta per FFT. Misura in release: 1,4 ms contro 2,4 ms per passata.

## 0.11.335 - 2026-11-23
- ALC in trasmissione con Hamlib (richiesta di Pascal F4LHL): nuova casella «In trasmissione leggi anche l'ALC» in Impostazioni › Radio (spenta di base, solo Hamlib, `read_tx_alc`). Prima Aurora non chiedeva mai l'ALC alla radio e il campo ALC del display restava «—»; con la casella accesa il display lo mostra in trasmissione, accanto a potenza e ROS. Provato con una radio finta (rigctld simulato), non con una vera; manca la voce nella Guida.

- Pagina del log: all'apertura non e' selezionato nessun QSO (e nemmeno dopo una cancellazione), cosi' non si puo' cancellare tutto per sbaglio; per esportare l'intero log si usa «Seleziona tutti». Richiesta di ON7KEC (#88).

## 0.11.334 - 2026-11-22

- Olivia e Contestia hanno le frequenze nel selettore delle bande: dal piano IARU Regione 1 (PDF dell'ARI del 2020), che non ha frequenze di chiamata per loro, una frequenza per banda dentro i tratti dei digimodi a banda stretta (500 Hz al massimo), cosi' il segnale con 500 Hz di banda resta nel tratto. Entrando nel modo da un'altra pagina la radio va sulla loro banda (prima restava dov'era). Con la banda di 1000 Hz il segnale esce da quei tratti. Provato con una prova automatica sui limiti dei tratti.

- Olivia e Contestia nell'ADIF: Olivia si scrive `OLIVIA` col sottomodo (per esempio `OLIVIA 8/250`) solo se e' uno dei sette definiti da ADIF 3.1.4, Contestia si scrive `CONTESTI` (senza sottomodi); l'importazione rilegge `CONTESTI` come Contestia. Toni e banda il cui tono piu' basso starebbe sotto lo zero non entrano nell'audio: ricevitore e trasmettitore li rifiutano invece di spostare in silenzio il centro. Provato con prove automatiche.

- Olivia e Contestia nell'interfaccia: si scelgono dal selettore dei modi della pagina dei modi testuali (e da quelli di SSTV e WEFAX) e dal menu Modo come PSK31, RTTY e CW, con i sottomenu Toni e Banda, due tendine nella barra in basso e l'S/N del sincronismo, i campi (toni, banda, margine e integrazione del sincronismo, soglia dello squelch con suggerimenti) nelle impostazioni del modo e in Impostazioni › Per modo; avviso se toni e banda non entrano nella banda audio e messaggio chiaro se il motore rifiuta la trasmissione; macro `<SET TONES>`, `<SET BW>` e `<SET SUBMODE>` collegate ai due modi; nel log il modo si scrive OLIVIA o CONTESTIA. Nella Guida una sezione sui due modi (varianti consigliate, toni e banda uguali sulle due stazioni, squelch) e nei crediti Pawel Jalocha e fldigi. Testi in otto lingue. Provato con prove automatiche e guardando le pagine a schermo (menu, barra, impostazioni, nei due temi e a 1024, 1280 e 1640 punti). Restano: il nome del modo con il sottomodo nell'ADIF, le frequenze di chiamata (non ci sono nel piano), la verifica del salvataggio di toni e banda fuori dall'audio dal lato del motore e la taratura con la radio vera.

- Olivia e Contestia nel motore dei modi testuali (ancora senza interfaccia: non si vedono nel programma): nuovi `DigiMode::Olivia` e `DigiMode::Contestia` con impostazioni salvate (toni, banda, margine e integrazione del sincronismo, soglia dello squelch); ricezione dal flusso a 12 kHz (decimatore 12->8 kHz con filtro FIR a fase lineare) con squelch a due livelli che toglie i caratteri senza senso nel silenzio; trasmissione a blocchi dal testo digitato, dalle macro o dal flusso (interpolatore 8->12 kHz, il blocco a meta' si completa e il PTT si rilascia a fine testo). Provato con anelli chiusi nel servizio (Olivia 8/250 e 32/1000, Contestia 16/500) con rumore, testo scritto durante la trasmissione, squelch nel silenzio e prove dei ricampionatori. Correzione in tutti i modi: un carattere che non produce subito audio si segna come partito con l'audio seguente (prima in anticipo, anche per i caratteri sconosciuti in CW e RTTY). Restano: menu e finestre, macro `<SET SUBMODE/TONES/BW>`, nome del modo nel log (ADIF), taratura con la radio vera.

- Olivia e Contestia, terzo pezzo (ancora non nel programma): il ricevitore in Rust (`mode-digi/src/olivia_rx.rs`): equalizzazione dello spettro, demodulatore con FFT nostra, decodifica a decisione morbida, sincronismo su tempo e frequenza con soglia di S/N, riscritti dalla libreria di Jalocha di fldigi 4.2.13. Provato con fldigi come arbitro: sull'audio pulito stesso testo, stesso offset di frequenza e S/N entro lo 0,3%; con rumore crescente decodifica quanto fldigi (630 caratteri per variante: 330/330, 459/459, 269/270, 387/387, 325/326, 298/300); nessun panico con audio vuoto, zero, rumore, NaN; 60 secondi di audio in circa 0,1-0,2 s (350-570 volte il tempo reale, in profilo di sviluppo). Mancano il collegamento al programma (modo nel menu dei modi testuali, finestre, trasmissione) e la prova in onda.

- Olivia e Contestia, secondo pezzo (ancora non nel programma): il trasmettitore in Rust (`mode-digi/src/olivia.rs`: modulatore MFSK a 8000 Hz con finestra a coseno rialzato, sovrapposizione a meta' simbolo, codice di Gray e fase casuale). Provato contro il ricevitore di fldigi 4.2.13 compilato come arbitro: il testo trasmesso torna uguale in Olivia 4/250, 8/250, 8/500, 16/500 e 32/1000, in Contestia 16/500 e anche con rumore. Mancano il ricevitore, il modo nel menu e la trasmissione dal programma.

## 0.11.333 - 2026-11-22

- Olivia e Contestia, primo pezzo (non ancora nel programma, nessuna modifica visibile): il codificatore FEC riscritto in Rust (`mode-digi/src/olivia.rs`) e confrontato blocco per blocco con quello della libreria di Jalocha di fldigi 4.2.13, compilato come arbitro nelle prove (feature `fldigi-oracle`): identico per Olivia e Contestia, da 2 a 256 toni, su 200 blocchi casuali ciascuno. Seguono il modulatore, il demodulatore con l'aggancio del sincronismo, il modo nel menu dei modi testuali.

- DX Cluster, colonna del modo: gli spot nei tratti «narrow band modes - digimodes» del piano IARU Regione 1 (letto dal PDF dell'ARI: 1838-1843, 3570-3600, 7040-7050, 10130-10150, 14070-14099, 18095-18109, 21070-21110, 24915-24929, 28070-28150 kHz) senza altro indizio ora mostrano «DIGI» (il filtro «Digi» li trova); prima il modo restava vuoto, per esempio uno spot a 14,092 MHz con solo «QSX 14.093». Il commento e le frequenze di lavoro note (FT8, FT4, WSPR...) vincono ancora; beacon e tratti misti restano senza modo.
- Display compatto della radio: prova automatica che l'ALC compare (con il valore della radio, o un trattino se non lo manda).

- Schede di WEFAX, SSTV, Propagazione e Statistiche: una finestra sola per scheda (nel WEFAX la scheda «Ricezione» e le altre avevano dentro un secondo riquadro arrotondato con il suo bordo), e le barre del titolo combaciano con il riquadro, con gli angoli in alto arrotondati (prima erano dritti e sporgevano di un paio di punti, e in SSTV il titolo si tagliava). Correzione di un difetto introdotto dalla modifica dei riquadri.

- Barra del WEFAX: la pagina non ha piu' la larghezza massima, cosi' la barra si allunga quanto la finestra e tutto sta su una riga sola (prima AFC e SQL andavano a capo); il menu della stazione ha il carattere piu' grande (14,5) e il testo e' allineato a destra, vicino ai pulsanti ▲ ▼.
- Display compatto della radio (schermi stretti e pagina WEFAX): oltre a S, potenza e ROS c'e' anche l'ALC (se la radio lo manda; senza, un trattino). Lo stile «Pannello FT-2000 con ROS, ALC e potenza» lo aveva gia'.

## 0.11.332 - 2026-11-22

- WEFAX, la vista riparte da zero con una cartina nuova: appena comincia il segnale della cartina nuova (la fasatura, circa 35 secondi prima delle prime righe) la cartina di prima sparisce dalla vista; prima restava li' fino alle prime righe nuove.
- WEFAX, guardare le cartine salvate mentre si riceve: il visore in grande non tocca la ricezione (gira nel motore); ora in alto compare un segnalino verde «Ricezione in corso» con le righe che arrivano, cosi' si vede che continua (richiesta del proprietario). Nella Guida una voce per la chiusura automatica, la vista che riparte e il visore.

- WEFAX, la cartina si chiude e si salva quando finisce davvero: il tono di fine (450 Hz) ora si riconosce anche misurando la potenza sul tono (due finestre di mezzo secondo di fila), non solo contando le transizioni, che con il filtro stretto o una sintonia leggermente fuori non superavano le soglie. Sulle registrazioni vere di DDK3 la cartina si chiudeva da sola solo a segnale finito, da 24 a 42 secondi dopo la fine vera (con 50 righe in piu' di coda e segnata come incompleta); ora si chiude al tono, completa, con le righe giuste. Nel resto dell'immagine la potenza sui 450 Hz resta sotto 0,1, sul tono e' tra 0,6 e 0,9. Prova automatica con un tono debole e mezzo minuto di portante dopo (fallisce senza la correzione).

- Pagina Log: dopo aver cancellato dei QSO, o quando ne arriva uno nuovo da un altro log, le righe non restavano scelte e il testo appariva scuro e spento (le righe non scelte sono attenuate); tornando nella pagina tornava tutto bianco. Ora dopo una cancellazione i QSO rimasti tornano tutti scelti, e un QSO nuovo si sceglie da solo se prima era scelto tutto (se avevi tolto qualche riga dalla scelta, resta com'e'). Prove automatiche: falliscono senza la correzione (segnalazione di Luc, #88).

- «Rimanda i QSO persi»: prima di rimandare i QSO tenuti da parte, se si conosce il database di Log4OM, Aurora guarda nel suo log e manda solo quello che manca (stesso nominativo, banda e modo entro un quarto d'ora = c'e' gia', non si rimanda): niente doppioni se i QSO erano gia' arrivati per altra via (per esempio importati a mano). Senza il database noto, o con code scritte da versioni precedenti, i QSO partono come prima. Provato con prove automatiche del confronto, non con una Log4OM vera.

- Menu a tendina aperti: le voci hanno sempre sfondo e testo propri (scuro con testo chiaro nel tema scuro, bianco con testo scuro nel chiaro): prima, con il testo chiaro del menu su uno sfondo chiaro, non si leggeva niente (per esempio il menu dei modi dell'SSTV).
- Barra del WEFAX: il misuratore accanto alla frequenza e il nome della stazione non sono piu' tagliati (se manca spazio la riga va a capo); la scritta «RX» in ricezione e' un riquadro verde pieno ben visibile, nei due temi (anche nella barra dell'SSTV).

- Display della radio, nuovo stile «Pannello Yaesu FT-2000 con ROS, ALC e potenza» (richiesta di Pascal): come il pannello FT-2000 ma con tre righe grandi tra il VFO A e l'S-meter (ROS 1:x, ALC in percentuale, potenza in trasmissione in W) e solo le due frequenze VFO A e VFO B; piu' largo (792 punti). Si sceglie in Impostazioni › Radio › Stile del display; non cambia gli altri stili.

- Riquadri di tutte le pagine identici a quelli della Stazione (FT8), nei due temi: Satelliti, WEFAX, SSTV, Propagazione e Statistiche hanno lo stesso filo (viola in scuro, aurora in chiaro), gli stessi angoli di 10, la barra del titolo alta 25 con il gradiente, titolo a 12 normale e maniglia a puntini; SSTV ha ora la barra «Ricezione», e Registro, Ricevute e Trasmesse hanno la loro. Le pagine PSK, RTTY e CW usavano gia' i riquadri della Stazione. Il Fox resta con i suoi colori.

- Log: la pagina del log si rilegge da sola quando arriva un QSO da un altro log (Log4OM, OpsLog, HRD…) o se ne registra uno: prima il QSO era gia' nel log di Aurora (il contatore diceva «ricevuti») ma l'elenco non si aggiornava finche' non si ricaricava la pagina (segnalazione di Luc, #88). Il motore manda l'avviso `log_in` senza passare dal bus dei QSO registrati, quindi nulla viene rimandato fuori.

## 0.11.331 - 2026-11-22

- Livello separato per il Tune (richiesta di Pascal, come `pwrBandTuneMemory` di WSJT-X): nelle impostazioni audio una casella (spenta di fabbrica) fa avere al Tune il suo livello «Lvl TX» per ogni banda; finito il Tune, o alla prima trasmissione vera, torna il livello normale.

- WEFAX, «L'AFC corregge anche la radio»: nuova casella nelle impostazioni di ricezione (spenta di fabbrica, serve l'AFC acceso e la radio collegata con Hamlib): tra una cartina e l'altra, mai dentro l'immagine, lo scarto misurato dall'AFC (almeno 30 Hz) si porta sulla frequenza della radio con un solo comando di frequenza, al massimo ogni 20 secondi, e la correzione del decodificatore riparte da zero. Cambia la frequenza della radio e quella registrata. Provato con una prova automatica della decisione, non con la radio.
- Pagine testuali (PSK, RTTY, CW): la barra dei menu (File, Modifica…) e i tasti macro hanno lo stesso carattere e gli stessi angoli degli altri modi (i colori dei tasti restano quelli della loro funzione); nella barra in basso le caselle di frequenza, larghezza e baud mostrano i numeri per intero (prima «1000,0» veniva tagliato).
- WEFAX, «Calibra la scheda audio»: nuovo pulsante nelle impostazioni di ricezione, accanto al «ppm appreso»: dopo aver ricevuto bene una cartina da una stazione con tempi precisi (DDK3) porta l'errore appreso nel campo dell'inclinazione e lo azzera, cosi' la correzione resta fissa (come il pulsante omonimo dell'SSTV); il totale non cambia.
- WEFAX, «Imposta inizio riga»: nuovo pulsante accanto a «Misura inclinazione» (visore in ricezione e finestra delle cartine salvate): un clic sulla colonna che deve diventare il bordo sinistro (per esempio la cornice) e la cartina si sposta li' (a capo): per l'immagine in arrivo e per le righe che seguono, oppure su una copia della cartina salvata (o al posto dell'originale). Serve per le stazioni come DDK3 la cui fasatura non basta a centrare la cartina. Provato con prove automatiche (spostamento delle righe e del decodificatore), non sul segnale vero.
- Satelliti, seguire la manopola: Aurora accetta la nuova frequenza solo dopo quattro letture uguali di fila (circa quattro secondi a manopola ferma, prima due): la radio rimanda la frequenza con qualche secondo di ritardo e una lettura vecchia ripetuta sembrava «manopola ferma», cosi' Aurora riscriveva la frequenza di prima e la radio «tornava indietro» (Vladimir, pacchetto `1BBFEB78`, SSB e CW su RS-44). Provato con una prova automatica, non con la radio.
- Satelliti, IC-820H con la manopola: la prova CI-V non fallisce piu' se la ricezione si muove di poco mentre si prova (Doppler o manopola girata: prima bastavano 20 Hz di scarto per dire «non e' la banda secondaria»; ora valgono fino a 100 kHz come stessa banda), la conferma ammette 300 Hz (la radio in modo SAT sposta da sola la trasmissione girando la manopola: 219 Hz di scarto fra scritto e riletto) e mentre la manopola gira Aurora non scrive nemmeno la trasmissione (pacchetto `1BBFEB78` di Vladimir, 0.11.330). Provato con prove automatiche, non con la radio.
- Potenza per banda: nuova casella «Ricorda la potenza di trasmissione per ogni banda e modo» nelle impostazioni Audio (come «Remember power settings by band» di WSJT-X, spenta di fabbrica): prima la memoria esisteva nel motore ma si accendeva solo con una variabile d'ambiente; ora e' un controllo che si ricorda tra un avvio e l'altro. Il livello separato per il Tune di WSJT-X non c'e' ancora.
- Satelliti, IC-820H: la conferma della frequenza di trasmissione scritta con il CI-V ammette 100 Hz di scarto (prima 10): la radio arrotonda al suo passo di sintonia e la conferma falliva per 14 o 33 Hz, spegnendo il ripiego senza un vero errore (pacchetti di Vladimir `56131B9B` e `3C6019AE`: la trasmissione «si fermava» e serviva «Connetti»). Resta bocciato uno scarto di un chilohertz. Provato con una prova automatica.
- Satelliti, seguire la manopola: confermato sul pacchetto `56131B9B` di Vladimir (AO-7, TS-2000 di un altro operatore): la ricezione girata a mano diventa la frequenza scelta e la trasmissione la segue.
- Livelli: il cursore «Lvl TX» mostra i dB di attenuazione (come «Transmit drive» di WSJT-X) invece della percentuale; la barra del livello di ricezione scrive i dB sotto la barra; nuova casella «Non toccare i volumi di Windows» nelle impostazioni Audio (su Windows): niente cursore del volume di registrazione, AUTO spento, «Lvl TX» solo come attenuazione del segnale.
- SSTV, visore: Canc cancella la foto (Invio conferma, Esc annulla senza chiudere il visore; nella scelta di piu' foto Canc cancella quelle scelte); il salvataggio e' un collegamento normale all'immagine (prima un indirizzo creato al volo che spesso non partiva); frecce rotonde e leggere, pulsanti e cursori sempre leggibili sul fondo scuro.
- WEFAX e SSTV, testata: le caselle non si sovrappongono e il testo non e' tagliato (menu del modo e della frequenza con lo spazio per la freccia, stessa dimensione dei caratteri).
- Satelliti, IC-820H: la trasmissione CI-V fallita si riprova dopo 15 secondi (prima 60): se SAT era spento sulla radio e lo si riaccende, la trasmissione torna senza aspettare un minuto e senza premere «Connetti» (segnalazione di Vladimir, pacchetto `3C6019AE`: la prova si e' ripetuta da sola ma lui ha riconnesso prima del minuto). Il caso si scopre alla prima lettura, senza toccare la radio.
- SSTV: nelle miniature delle foto le ricezioni incomplete (poche righe, sincronismo scarso) stanno in fondo alla fila e sono attenuate, cosi' le foto buone restano davanti; il visore le scorre nello stesso ordine.
- Fox: i controlli hanno la stessa forma delle altre pagine (angoli di 8, testo a 600, menu con la stessa freccia); la pagina resta «neon» per scelta.
## 0.11.330 - 2026-11-22

- Barre del titolo: i riquadri della pagina Satelliti e della pagina WEFAX hanno la barra con lo stesso gradiente (verde menta, azzurro, lilla; nel tema scuro verde petrolio, blu, viola) delle finestre della Stazione; menu, pulsanti e campi della pagina Satelliti hanno la stessa forma degli altri modi. Guardato a schermo nel tema scuro. Restano uguali a prima le barre di SSTV e delle pagine testuali (PSK, RTTY, CW) e la pagina Fox.
- Satelliti, seguire la manopola: con il Doppler acceso, se si gira la manopola della radio per sintonizzare una stazione (per esempio RS-44 in SSB), Aurora legge la nuova frequenza di ricezione, la prende come frequenza di discesa scelta e la trasmissione la segue con lo stesso scarto: il Doppler continua da li' e la radio non torna piu' dov'era. Si accorge del cambio dopo un paio di secondi, a manopola ferma; mentre gira non riscrive la ricezione; i salti oltre 80 kHz (cambio di banda) non si seguono. Casella «Segui la manopola della radio» nelle impostazioni dei satelliti (accesa di fabbrica). Provato con prove automatiche, non con la radio.
- SSTV, visore delle foto: lo sfondo non e' piu' sfocato (fondo scuro pieno e riquadro con cornice); cancellando una foto il visore resta aperto e passa alla seguente (o alla precedente) invece di chiudersi.
- Controlli uniformi: la barra dei modi della Stazione (modo, sottomodo, AP, Prof., azzeramento, banda e frequenza), la testata delle pagine SSTV, WEFAX e testuali (PSK, RTTY, CW), i pulsanti e i menu dentro SSTV e WEFAX e la barra in basso delle pagine testuali (RX, Sq, AFC, BPF, Lock, Snap, frequenza, larghezza, baud) hanno la stessa forma della barra a segmenti di riferimento: altezza 28, bordo lilla, angoli di 8, testo 12 px a 600 centrato, menu a tendina con la stessa freccia; acceso in verde. Guardato a schermo nel tema scuro (Stazione in JT65, WEFAX, SSTV, RTTY); tema chiaro con le stesse regole dei segmenti ma non guardato. Restano da uniformare la pagina Satelliti, Fox e le barre dei menu e delle macro.
- SSTV: le frecce delle miniature e del visore sono chevron sottili in un pulsante a pillola che si accende al passaggio, al posto dei triangoli. Non provato a schermo.
- Impostazioni › Aspetto: la tendina della lingua non ha piu' una doppia cornice (il pulsante interno non disegna un secondo bordo e l'anello di focus sta dentro il riquadro). Non provato a schermo.
- WEFAX, stazioni senza tono d'inizio e con la fasatura corta (DDK3 su 7880 kHz: bianco fisso, solo due barre di fasatura da circa il 90% di nero, poi subito la cartina): la ricezione restava in «In attesa» per sempre e la cartina andava persa. Ora la fasatura si cerca anche aspettando il tono d'inizio, una riga di fasatura vale con il 80% di nero (prima il 94%) e con poche righe ci si allinea sull'ultima buona (con il periodo di riga nominale, non misurato su una sola riga); inoltre, se un falso tono d'inizio porta in attesa della fasatura che non arriva, dopo 90 s si torna ad aspettare il tono. Provato con due prove sintetiche e sul WAV reale di una cartina di DDK3 (ora parte, esce dritta e intera); resta da verificare lo spostamento laterale di quella cartina.
- SSTV, Guida e suggerimento di «Calibra la scheda audio»: spiegano passo per passo come si calibra e con quali fonti (cartine WEFAX DWD di Pinneberg, DDK3: 3855, 7880 e 13882,5 kHz; il «ppm appreso» del WEFAX si puo' copiare nel campo dell'SSTV); in tutte le lingue.
- WEFAX: il suggerimento del pulsante AFC spiega che il valore mostrato (per esempio +36 Hz) e' la correzione in corso e non un guasto, e non cita piu' i 150 Hz di base (il limite sta nelle impostazioni WEFAX); in tutte le lingue.
- Mappa DX e propagazione: zoomando le tessere della cartina non lampeggiano piu' (le tessere si aggiornano a zoom finito e quelle del livello precedente restano finche' arrivano le nuove). Non provato a schermo.
## 0.11.329 - 2026-11-22

- Impostazioni: Informazioni e' l'ultima voce del menu (dopo Guida e Novita') e il suo pulsante non mostra piu' il numero di versione; nella pagina Informazioni il riquadro «Sostieni Aurora» passa nella colonna di sinistra sotto la dedica e i collegamenti salgono.
- Impostazioni › Dati personali: il campo email ha lo stesso aspetto degli altri campi (era un campo di tipo «email» senza lo stile dei campi di testo).
- Impostazioni › Audio: il contenuto e' meno largo (elenchi e cursori non si stirano piu' su tutta la finestra).
- Mappa DX e mappa della propagazione: lo zoom con la rotella e' continuo (prima a un quarto di livello, che sembrava a scatti).
- Cascata: il divisore fra cascata e spettro (la barra con il trattino chiaro) si afferra di nuovo: lo strato dei marcatori Rx/Tx lo copriva e passandoci sopra si spostava la frequenza invece di ridimensionare lo spettro.
- Satelliti, IC-820H (#83): la trasmissione con trame CI-V dirette si riprova da sola un minuto dopo un fallimento (prova o scrittura), senza dover premere «Connetti» nelle impostazioni. Prima, spegnendo SAT sulla radio la prova falliva (le due bande uguali) e restava ferma fino alla riconnessione, anche dopo aver riacceso SAT (segnalazione di Vladimir con RS-44 e AO-7).
- PTT: cambiando radio (o modello) in Impostazioni dopo l'avvio la trasmissione continua a funzionare: prima la catena costruita all'avvio rifiutava ogni trasmissione con «PTT: radio cambiata» fino al riavvio di Aurora (pacchetto di un IC-820H con modello 3034 poi 3032: 19 trasmissioni fallite in tre ore). Con il PTT spento la catena passa alla radio nuova; con il PTT acceso sulla radio vecchia la guardia resta.
- Orologio: lo stesso errore della correzione (per esempio «serve avviare Aurora come amministratore») si scrive nel registro una volta sola invece che a ogni controllo (ogni minuto, centinaia di righe al giorno).
- Satelliti, mappa: passando da FT8 ai Satelliti non compare piu' per un attimo la mappa semplice prima della Terra: la foto gia' caricata resta in memoria tornando sulla pagina e, mentre la prima volta carica, si vede il fondo mare scuro; la mappa semplice resta solo se la foto non si carica.
- Satelliti, mappa: girando la rotella la foto non appare piu' sgranata al primo movimento (le copie ridotte della Terra si preparano subito dopo il caricamento, invece di disegnare dalla foto intera in qualita' bassa).
- Satelliti, mappa: dove e' notte la Terra di giorno resta visibile, scurita da un velo, con le luci delle citta' sommate sopra (prima la foto delle luci copriva tutto: coste e rilievi sparivano e con lo zoom sembrava sgranata).
- Satelliti, mappe: tre Terre della NASA tra cui scegliere (tutte a 8192 x 4096 px, agosto 2004): «Terra (satellite NASA)» con rilievo e fondali marini, di base e scelta da «Automatica» (non piu' «Contour HiRes»), «Terra (NASA, con rilievo)» e «Terra (NASA, solo colori)». Nomi riservati `:terra`, `:terra-rilievo`, `:terra-base`. La notte resta la foto delle luci delle citta'.
- Satelliti: sulla mappa i satelliti hanno la stessa icona (corpo con due pannelli solari) al posto del puntino e la ISS la sua sagoma con il traliccio e i pannelli; il satellite scelto ha il cerchio intorno.
- Satelliti: la stella della stazione sulla mappa e' piu' piccola (raggio da 10 a 7 punti, contorno piu' sottile).
- Satelliti: lo zoom automatico all'entrata nell'area di acquisizione si ferma a 3x (prima fino a 6x in «Entrambi» e 8x in «Area»); all'uscita la mappa torna intera come prima. A mano si ingrandisce ancora fino a 8x.
- Tema scuro: il testo e' bianco ovunque (colore principale `#ffffff`, secondario e etichette quasi bianchi), comprese le etichette di SSTV/WEFAX, le impostazioni, la pagina Fox, il righello e i riquadri della trasmissione. Il tema chiaro non cambia.
- Aggiornamenti, controllo di Aurora: se l'API di GitHub risponde con un errore (limite di 60 richieste all'ora per indirizzo, rete aziendale, filtri, 5xx) Aurora prova la pagina «latest», che non ha quel limite, e ne legge il numero della versione dal reindirizzamento, cosi' la cartolina «Aurora X e' pronta» compare lo stesso (senza le note); il motivo dell'errore va nel registro dell'agente (`aurora-agente.log`). Prima compariva «Controllo non riuscito» per qualunque errore.

## 0.11.328 - 2026-11-21

- IC-820H, trasmissione dei satelliti con trame CI-V dirette (#83): le trame ora passano da `rigctld` con `W` e il numero esatto di byte da leggere (eco piu' risposta, e senza eco la sola risposta); con `w` Hamlib non aveva un terminatore per le Icom e andava in timeout, e la prova di sicurezza falliva gia' alla prima lettura. Nel pacchetto di assistenza (`radio.json` > `ic820h_civ`) il metodo usato e i byte inviati e ricevuti di ogni passo.
- IC-820H, trasmissione sul secondo VFO: con Main e Sub letti tutti e due sulla banda alta la trasmissione VHF veniva scritta sopra la ricezione e data per riuscita (riletta 300 MHz piu' in alto). Ora le bande si deducono dalla lettura di Main, prima di scrivere si rilegge il VFO di trasmissione e una rilettura in un'altra banda e' un errore.

## 0.11.327 - 2026-11-21

- Ricevi i QSO da altri log (#88): Aurora ascolta su una porta UDP (di base 12062, solo 127.0.0.1; «Ascolta anche sulla rete di casa» per 0.0.0.0) i QSO che Log4OM, OpsLog, N1MM+ o HRD Logbook inoltrano in uscita e li aggiunge al suo log. Riconosce da sola il record ADIF (uno o piu' record, con o senza intestazione), l'XML `contactinfo`/`contactreplace` di N1MM e i messaggi QSO Logged (5) e Logged ADIF (12) di WSJT-X. Lo stesso QSO gia' presente (nominativo, banda e modo, inizio entro 5 minuti) non si aggiunge due volte: si completano solo i campi vuoti. I QSO ricevuti non ripartono verso i destinatari UDP, il file ADIF, il TCP, LoTW, QRZ o ClubLog (niente cicli). Nel log la colonna nuova `source` dice da quale programma arrivano. Voce in Impostazioni > Programmi collegati, spenta di base, con lo stato «In ascolto sulla porta N, ricevuti X QSO, Y gia' presenti, Z scartati»; porta occupata o porta di invio di Aurora mostrate come errore, il resto continua.
- WEFAX, cartina aperta in grande: si apre adattata (tutta visibile, in larghezza e in altezza) e ha gli strumenti per guardarla bene: schermo intero (pulsante o tasto F, si esce anche con Esc), zoom con − + e percentuale, «Adatta» e «1:1», Ctrl con la rotella e doppio clic fra adatta e 1:1; con l'immagine piu' grande della finestra si sposta trascinandola col mouse (cursore a mano) o con un dito. Tasti: + − zoom, 0 adatta, 1 pixel reali, F schermo intero, R e L ruotano. Dopo una rotazione si riadatta. Compare «Scarica l'audio» se la cartina ha la registrazione. La barra degli strumenti va a capo sugli schermi stretti. Testi in otto lingue e nella Guida.
- WEFAX, visore della cartina in arrivo: parte adattato alla larghezza del riquadro (prima a pixel reali e con la cartina da 1809 px compariva la barra orizzontale), segue il ridimensionamento della finestra e non ha barra orizzontale. I pulsanti − e + passano a una scala numerica dalla scala di adesso, il pulsante «Adatta» (piccolo, nella stessa riga dello zoom) torna all'adattamento; «Segui l'immagine in arrivo» funziona anche adattato.
- WEFAX, registrazione dell'audio: ogni cartina ricevuta si registra da sola anche in un file WAV (12000 Hz, mono, 16 bit, circa 1,4 MB al minuto, sui 15 MB per una cartina da 10 minuti) nella sottocartella `audio` della cartella delle cartine, con lo stesso nome della cartina, dal tono d'inizio (con 10 secondi prima) alla chiusura; se la cartina viene scartata il file si cancella. Nella scheda «Ricezione»: casella «Registra l'audio di ogni cartina» (accesa), giorni per cui tenere le registrazioni (7, 0 = sempre) con lo spazio stimato, pulsanti «Apri la cartella delle cartine» e «Apri la cartella dell'audio» (dal telefono o da un altro PC spenti, con il percorso da copiare). La registrazione di una cartina si scarica con `GET /api/v1/wefax/images/{id}/audio`; cancellando la cartina se ne va anche l'audio. Un errore del disco ferma solo la registrazione, mai la ricezione.
- WEFAX, inclinazione automatica: si raddrizzano anche le cartine che iniziano con un'ampia intestazione bianca o hanno una griglia regolare di meridiani. La stima ora prosegue fino alla riga 3000 (prima si fermava alla 400) e cerca prima una stima grossolana su righe vicine, poi quella precisa, cosi' il passo della griglia non la confonde.
- WEFAX, visore: durante la ricezione la parte alta della cartina non diventa piu' bianca. Ogni volta che il foglio cresceva (ogni 512 righe) React riscriveva l'altezza del canvas e il browser lo svuotava, cancellando le righe gia' ricevute (restavano solo le nuove); ora la misura del canvas si imposta solo a mano e il disegno resta.

- Satelliti, IC-820H (#83): nuova casella «IC-820H: scrivi la trasmissione con comandi CI-V diretti (sperimentale)», spenta di fabbrica. Solo per il modello Hamlib 3032: prima una prova automatica senza scrivere frequenze (lettura `03`, `07 D1`, lettura, `07 D0`, lettura; anche con le selezioni invertite del modo satellite); se riesce, la trasmissione si scrive sull'altra banda (`07 D1`, controllo della banda, `05`, rilettura entro 10 Hz, `07 D0`, rilettura della ricezione) al massimo ogni 5 s e mai in trasmissione. Prova o scrittura fallite: nessuna scrittura fino alla riconnessione, il Doppler segue solo la ricezione. Esito con frequenze lette e risposte grezze nella pagina dei satelliti e in `radio.json` del pacchetto di assistenza (`ic820h_civ`). Provato solo con la radio finta.

- Pagine WEFAX e SSTV: nel menu del modo c'e' anche SSB (come nella pagina dei modi testuali).

- Elenco dei contest: linguette per modo (Tutti, SSB, CW, RTTY, PSK, Digitali, Altri) col numero dei contest; un contest con piu' modi compare in ognuna delle sue linguette, la ricerca vale dentro quella scelta. I modi si ricavano dal testo delle Note (poi dal nome), con `contestModes`.

## 0.11.326 - 2026-11-21

- WEFAX, barra in alto: i comandi non hanno piu' altezza fissa (le scritte e le frecce non si tagliano), sono un po' piu' grandi (22 px, carattere 11 px) e centrati sulla riga.

- Finestra RX (FT8 e gli altri modi a periodi): tolte la distanza in km e l'azimut dalla riga dei messaggi, per lasciare spazio al testo; nell'elenco principale restano come prima (impostazioni «Mostra la distanza» e «Azimut»).

## 0.11.325 - 2026-11-21

- PSK31 e PSK63, finestra di ricezione pulita come la lista «Segnali»: con l'AFC acceso la ricezione si aggancia da sola alla portante della stazione piu' vicina alla bandierina (entro ±15 Hz in PSK31, ±30 in PSK63), la segue nella deriva e ci resta anche con una stazione vicina piu' forte e nelle pause (se la vicina era gia' in onda prima della stazione scelta ed e' entro il limite, puo' agganciare lei: in quel caso un clic sulla stazione giusta); prima, con la bandierina fuori di 8 Hz o piu' in PSK31, l'AFC andava dalla parte sbagliata e usciva solo spazzatura. Lo Snap in PSK porta il clic al centro del segnale e non piu' su una delle due righe laterali (a ±16 Hz in PSK31, ±31 in PSK63). Con l'interruttore Squelch spento il PSK usa comunque la soglia di base 15, come la lista: nelle pause e nel solo rumore non si scrive piu' spazzatura (per aprirlo del tutto: Squelch acceso e soglia a 0).

- WEFAX, dopo una cartina finita con il tono di fine, una trasmissione con l'altro IOC che comincia subito (576 poi 288 o al contrario) si riconosce dal tono d'inizio e si riceve: lo strascico del tono di fine non fa piu' partire la fasatura a vuoto ne' spostare la sottoportante.

- WEFAX, «Ruota a sinistra» e «Ruota a destra» nella cartina aperta in grande dalla cronologia: ogni clic gira la cartina di 90 gradi e la salva subito al posto dell'originale (senza conferma), utile per quelle trasmesse di lato; la miniatura si aggiorna.

- WEFAX, barra in alto piu' compatta e leggibile: indicatore della frequenza della radio all'inizio, poi il menu del modo e quello delle stazioni; stato della ricezione come una sigla «RX» che lampeggia; ogni stazione mostra solo il nominativo della sua frequenza (a Pinneberg DDH3 sui 3855, DDK3 sui 7880 e DDK6 sui 13882,5 kHz) e la frequenza scelta e' in giallo; frecce ▲ ▼ piccole accanto al menu; testo leggibile nei temi chiaro e scuro; scheda «Ricezione» senza niente che sporga a destra.

- WEFAX, «Misura inclinazione» anche sull'ultima cartina salvata a ricezione finita (se ne fa una copia raddrizzata, l'originale resta).

- Altri contest in cartella, dai regolamenti ufficiali letti il 2026-11-21: **UBA DX CW** e **UBA DX SSB** (punti 10/3/1, per i belgi 1/2/3; sezioni UBA, prefissi belgi e paesi UE per banda; bonus dei QSO belgi; Russia e Bielorussia escluse), **REF Contest CW** (Championnat de France: gli stranieri lavorano solo i francesi, 1/3 punti, i francesi 6/15/1/2, /MM 3; dipartimenti dallo scambio, 00 di F6REF, prefissi d'oltremare e, per i francesi, paesi DXCC per banda), **EUDX Contest** (European Union DX Contest, CW e SSB: stati UE con l'oltremare 2/10/3/5, fuori UE 10/2/3/5; regioni UE dallo scambio e paesi DXCC/WAE per banda; doppi per banda e modo), **WAE DX Contest CW** e **RTTY** (1 punto per QSO e per QTC; elenco WAE per i paesi europei, paesi DXCC e aree numeriche per gli altri; pesi 80 m x4, 40 m x3, altre x2; in CW solo fra Europa e resto del mondo). Cabrillo `UBA-DX-CW`, `UBA-DX-SSB`, `REF-CW`, `EUDXC`, `DARC-WAEDC-CW`, `DARC-WAEDC-RTTY`. I moltiplicatori degli script per banda prendono il peso della banda (`mult_band`); i contest in cartella possono avere i QTC (`[contest] qtc`).

- Contest in cartella (`contest/`, con regolamento riassunto, fonti e prove automatiche): **CQ WW DX CW** (28-29 novembre 2026) e **CQ WW DX SSB**, **CQ WW RTTY DX**, **ARRL RTTY Roundup**, scritti dai regolamenti ufficiali letti il 2026-11-21. CQ WW: 0 punti nello stesso paese (ma zona e paese valgono), 2 fra paesi diversi del Nord America, 1 nello stesso continente, 3 fra continenti; zone CQ dallo scambio ricevuto (se manca, dal database dei paesi) e paesi DXCC + WAE (IT9, GM/s, TA1, 4U1V, JW/b, IG9) per banda; /MM solo zona. CQ WW RTTY: 1/2/3 punti, zone, paesi e QTH dei W/VE (48 stati + DC e 14 aree canadesi con le sigle del regolamento) per banda. Roundup: solo RTTY, 1 punto, stati, province e paesi DXCC una volta sola. Cabrillo con il nome ufficiale (`CQ-WW-CW`, `CQ-WW-SSB`, `CQ-WW-RTTY`, `ARRL-RTTY`) preso dalla cartella; il campo `zona_cq` dello scambio propone la zona del nominativo. Il database dei paesi tiene anche l'entita' WAE del nominativo (`wae_prefix`, per gli script dei contest); per gli altri contest i nominativi WAE restano nel paese DXCC.

## 0.11.324 - 2026-11-21

- Display radio compatto: in ricezione la lettura dell'S-meter (per esempio S9+6) sta alla fine della barra, nello stesso punto dove in trasmissione c'e' la potenza; in trasmissione la barra della potenza e il testo PWR sono rossi.

- WEFAX, «Decodifica da file…»: una registrazione WAV (non compressa, PCM a 8, 16, 24 o 32 bit o float, mono o stereo, da 6000 a 96000 Hz, fino a 200 MB) si passa al ricevitore come se arrivasse dalla scheda audio, a blocchi di un quarto di secondo con una pausa tra l'uno e l'altro (molto piu' in fretta del tempo reale ma senza occupare un nucleo intero), con un decodificatore a parte (l'errore di orologio ricordato della scheda non si sporca). Percentuale nello stato (`rx.decoding_file`, `rx.file_percent`), pulsante per fermarla, cartine nella cronologia anche con il salvataggio automatico spento; durante la decodifica l'ascolto dal vivo e' sospeso. Rotte `POST /api/v1/wefax/file` (corpo binario) e `POST /api/v1/wefax/file/stop`; un file non valido da' `bad_audio` con un messaggio chiaro. Guida e testi nelle otto lingue.

- WEFAX, soglia dello squelch nello spettro: con SQL acceso, a destra dello spettro compare una barra col livello del segnale (0-100) e una riga rossa tratteggiata all'altezza della soglia. La curva dello spettro e il livello dello squelch non hanno una scala comune (la curva si adatta al segnale, il livello e' un rapporto in banda contro il rumore ai lati), quindi la soglia sta sulla barra del livello e non sulla curva; il livello si aggiorna una volta al secondo (viene dallo stato). Guida e testi nelle otto lingue.

- WEFAX, correzione dell'inclinazione sulla cartina in corso: i pulsanti dell'inclinazione (`slant_ppm`) valgono subito anche sull'immagine in ricezione (il periodo di riga cambia per le righe nuove e le righe gia' scritte si raddrizzano con la stessa funzione dell'inclinazione automatica, senza interrompere ne' ricominciare l'immagine). Nuovo pulsante «Misura inclinazione» sul visore: due clic ai capi di una linea che dovrebbe essere verticale, dal numero di righe e dallo spostamento si ricava il ppm (`POST /api/v1/wefax/slant` con `ppm` o `points`) e si somma alla correzione a mano. Lo stesso pulsante nella cartina aperta in grande dalla cronologia raddrizza quella salvata (`id`): come nuova copia o, con la spunta e dopo conferma, al posto dell'originale. Guida e testi nelle otto lingue.

- WEFAX, pagina rifatta a schede (stile RTT) e centrata: cartina in arrivo in alto, spettro e cascata a sinistra in basso (senza scala in Hz, a filo del bordo), cartine ricevute a destra in miniature quadrate con frecce per scorrere, scheda «Ricezione» fino al bordo basso; niente barra di scorrimento nell'immagine vuota.

- WEFAX: tolti i pulsanti «Adatta» e «1:1»: la cartina si vede sempre a pixel reali (100 %), e i pulsanti − e + restano per cambiare la scala; la pagina ha una larghezza massima (visore e fascia in basso non si allargano oltre 68 rem) con i comandi accanto.

- WEFAX, cartine ricevute a griglia: 6 miniature per riga e 2 righe visibili (si scorre se sono di piu'), con i tre pulsantini (apri, scarica, cancella) in alto a destra sopra ogni miniatura e la data corta in basso a sinistra; un clic sulla miniatura la apre in grande.

- WEFAX: scheda dei comandi di ricezione piu' stretta con le impostazioni chiuse sotto «Impostazioni di ricezione» (si aprono con un clic); spettro piu' alto e cascata colorata piu' bassa, senza la scala in Hz; cartine ricevute con la data e i pulsantini (apri, scarica, cancella) in testa a ogni miniatura e la miniatura piu' grande; fascia in basso piu' larga per le cartine.
- Pagine bianche in Chrome: se l'interfaccia non parte compare scritto l'errore del browser (`diag.js`) e la traduzione automatica di Chrome, che puo' rompere la pagina, e' disattivata.
- Ricaricando la pagina (F5) da un browser su un altro computer si resta su WEFAX (o SSTV, modi testuali) invece di tornare a FT8; l'ascolto parte comunque solo con «Ascolta».

- WEFAX, ricezione piu' precisa: l'IOC si riconosce dal tono d'inizio (300 Hz: 576, 675 Hz: 288) prima della fasatura, senza toccare l'impostazione («IOC dal tono di avvio», accesa di base); l'errore di orologio della scheda audio misurato dall'inclinazione automatica si ricorda tra una cartina e l'altra (ppm appreso, in sola lettura, con «Azzera» e azzerato se cambia la frequenza di campionamento) e le immagini senza fasatura partono gia' dritte; i blocchi audio persi si contano e si mostrano con il consiglio di chiudere i programmi pesanti (coda del ricevitore piu' grande); l'AFC ha due limiti (passo massimo 25 Hz, limite globale «Limite AFC» 20-400 Hz), conta di piu' sul tono d'inizio e sulla fasatura ed e' piu' cauto dentro l'immagine, dove un solo picco non e' piu' preso per un tono fisso. Provato solo con il segnale sintetico.

- WEFAX, disposizione definitiva: la cartina in arrivo in alto; sotto, divisa a meta', a sinistra spettro e cascata e a destra le cartine ricevute alla stessa altezza (con tre pulsantini sopra ogni miniatura: apri, scarica, cancella, e sotto solo la data); a destra i comandi, piu' piccoli.

- WEFAX, nuova disposizione a tre colonne: a sinistra le cartine ricevute per tutta l'altezza della pagina, al centro il visore della cartina in arrivo (piu' alto, perche' sopra non c'e' piu' lo spettro), a destra lo spettro con la cascata e sotto i comandi; la casella delle frequenze e' di nuovo lunga (19 rem, carattere piccolo) e mostra la stazione intera.

- Aggiornamento: premendo «Installa e riavvia» la locandina delle novita' si chiude subito e resta solo la finestra dell'aggiornamento (prima restavano aperte tutte e due, una sopra l'altra, con il testo delle novita' che si vedeva attraverso); se l'installazione non parte la locandina torna con il messaggio d'errore.

## 0.11.323 - 2026-11-21

- WEFAX: inclinazione automatica dal contenuto dell'immagine (impostazione «Inclinazione automatica», accesa di base). Ogni 40 righe, fino alla 400, il ricevitore confronta righe distanti 16 con la correlazione incrociata (spostamento fino a 5000 ppm, picco a sotto-pixel, solo righe con contrasto e picco netto), prende la mediana come deriva per riga e corregge il periodo di riga (somma alla correzione a mano e alla fasatura, massimo 5000 ppm); le righe gia' ricevute si raddrizzano e si ristirano. Con una cartina sintetica a +1500, -1500 e +300 ppm la correlazione con l'originale passa da 0,08-0,17 a 0,93-0,94 (0,9475 senza errore), senza errore non cambia niente e su immagini uniformi o rumore non si muove nulla. Provato solo con segnale sintetico.
- WEFAX: l'elenco delle stazioni si apre da solo sull'ultima frequenza impostata, la evidenzia e la porta al centro (prima il menu del sistema la lasciava in fondo); frecce, Invio, Esc e un clic fuori funzionano come in un menu. Le miniature delle cartine ricevute mostrano la cartina intera (non piu' un ritaglio ingrandito) e le barre di scorrimento della pagina sono sottili e nei colori del tema.
- Informativa privacy (`docs/privacy.md`) e README: dalla 0.11.323 il segnale delle installazioni aperte si ripete circa ogni 40 minuti con un livello d'uso (0 ferma, 1 ricevuto, 2 trasmesso o QSO), sempre senza nominativi e senza indirizzi.

- Conteggio delle installazioni attive: oltre al segnale giornaliero, ogni circa 40 minuti mentre Aurora e' aperta parte un «battito» anonimo (codice casuale gia' in uso, versione e livello d'uso: 0 aperta e ferma, 1 riceve o decodifica, 2 trasmette o ha fatto un QSO; mai nominativi ne' IP), solo con l'interruttore «conta le installazioni attive» acceso. Il servizio dei rapporti ha `POST /v1/battito` (tabella `battiti`, migrazione `0005_battiti.sql`, un battito ogni 5 minuti al massimo per installazione) e `GET /v1/utilizzo` per il portale Analytics (protetto): aperte e usate per giorno, versione e paese, online nell'ultima ora. Il testo dell'interruttore lo dice nelle otto lingue.

- WEFAX: le cartine ricevute non occupano piu' una riga larga in fondo alla pagina: stanno in una colonna stretta accanto al visore (miniature una sotto l'altra, con apri, scarica e cancella; scorre da sola), e il riquadro del visore e' piu' basso, cosi' la pagina entra nello schermo con lo spettro e la cascata sopra. Sotto i 1100 pixel la colonna torna sotto il visore.

- Satelliti, ripiego a due VFO (IC-820H, #83): se la radio rifiuta il ripiego (per esempio con il Sub spento) non resta spento per sempre e la spunta «Trasmissione con due VFO» non si toglie piu' da sola dalle impostazioni: dopo un minuto si riprova da solo, cosi' la trasmissione torna a seguire il Doppler appena il Sub e' di nuovo acceso (pacchetto di Vladimir con AO-7, 2026-11-21: il ripiego era rimasto spento dalle 07:34 e la trasmissione non si muoveva).

- WEFAX: due frecce (su e giu') accanto al selettore delle frequenze per passare alla frequenza piu' alta o piu' bassa dell'elenco senza aprire il menu; la radio ci va, si impostano IOC e righe al minuto della stazione e la scelta si ricorda.

## 0.11.322 - 2026-11-21

- Satelliti, IC-820H con il Sub spento (#83): se `V Sub` e' rifiutato dalla radio (-9) Aurora non scrive piu' la frequenza di trasmissione sul «Main», che in quel caso e' la banda di ricezione: prima la ricezione 435,63 veniva sovrascritta con 145,96 e la radio restava su 145,96. Ora dice «il Sub della radio e' spento: accendilo per trasmettere sul secondo VFO» e la ricezione resta dov'e'; il Doppler segue la ricezione.

- Satelliti, ripiego a due VFO (IC-820H, #83): dopo aver scritto la frequenza di trasmissione, Aurora la rilegge dal VFO di trasmissione e scrive nel registro quanto ha scritto, riletto e lo scarto, cosi' un pacchetto di assistenza dice se la radio ha accettato il comando anche quando il suo display non si muove.

- WEFAX: sopra il visore lo spettro dell'audio con le righe del nero (1500 Hz) e del bianco (2300 Hz) e la riga del centro, e sotto la cascata con il righello in Hz; un clic porta li' il centro. In testata due interruttori: AFC (acceso di base, verde) segue da solo una sintonia sbagliata fino a 150 Hz, anche sul tono fisso che le stazioni mandano prima della cartina; SQL con la soglia (spento di base, 30 = circa 6 dB sopra il rumore) fa partire l'immagine quando c'e' un segnale che cambia e la chiude dopo 3 secondi senza segnale. Le impostazioni vecchie si leggono.

- WEFAX: scegliendo una frequenza dal menu si impostano anche IOC e righe al minuto della stazione (120/576 per tutte quelle dell'elenco, dal documento NOAA del 7 marzo 2025): il ricevitore non riconosce l'IOC da solo, e uno lasciato a 288 a mano resta tale cambiando stazione.

- Cursore Pwr rinominato «Lvl TX» (it), «TX Lvl» (en), «TX-Pegel» (de), «Niv TX» (fr, es, pt), «TX-niv» (nl): e' il livello audio di uscita verso la radio, non i watt. Di fabbrica attenua il segnale generato, come WSJT-X e JTDX, e Aurora non scrive mai il volume di Windows (segnalazione di Pascal F4LHL: con il volume di Windows a 50 % l'ALC dell'Icom andava al massimo e il segnale si distorceva). Nuova casella in Impostazioni > Audio, sotto il cursore dell'uscita, «Lvl TX = volume di Windows» (solo su Windows, spenta di fabbrica) per chi si trova bene con il comportamento di prima. Un file dei controlli scritto prima riparte da 0 dB di attenuazione e senza livelli per banda, cosi' l'uscita resta quella di prima. Suggerimento sul cursore: ALC a zero o appena visibile = livello giusto, ALC alto = abbassa Lvl TX, i watt si regolano con RF Power sulla radio. Guida e testi in sette lingue; le cinque frasi della Guida riscritte non hanno ancora la traduzione olandese (ricadono sull'inglese).

## 0.11.321 - 2026-11-20

- Impostazioni radio, Hamlib: pulsante «Usa un rigctld gia' acceso» (modello «NET rigctl», indirizzo 127.0.0.1:4532 se non ce n'e' gia' uno di rete, condivisione spenta) per chi ha il suo Hamlib avviato per primo (segnalazione #87).
- PSK e RTTY: menu File «Importa le macro di fldigi…». Legge il file di macro di fldigi, traduce i tag con lo stesso significato (i altri restano nel testo e vengono elencati), mette le macro sui tasti F1-F12 e sulle file Ctrl, Maiusc, Ctrl+Maiusc; si sceglie se per tutti i modi o solo per quello in uso e se aggiungere (cambiano solo i tasti del file) o sostituire il gruppo. Annullabile.
- Aggiornamenti: casella «Aggiorna da solo quando Aurora e' ferma» (spenta di base, solo sul PC principale): a pacchetto pronto installa da sola solo se non si trasmette, la trasmissione non e' abilitata, non c'e' un QSO ne' stazioni in coda e da 10 minuti non si tocca mouse o tastiera.

## 0.11.320 - 2026-11-20

- Satelliti, IC-820H: la lettura delle bande dei due VFO (Main/Sub) aspetta 700 ms dopo ogni cambio di VFO (Hamlib restituiva la stessa frequenza su tutti e due e Aurora ricadeva sulla coppia fissa: pacchetti di Vladimir, 0.11.318 e 0.11.319), scrive nel registro le due frequenze lette e, se la lettura non e' chiara sul modello 3032, usa la disposizione di fabbrica (Main = 144 MHz, Sub = 430 MHz). Provato con la radio finta, non con la radio vera.

- Licenze: l'installatore porta ora in cartella anche `THIRD-PARTY-NOTICES.md` (crediti e licenze del codice derivato e delle librerie), accanto alla licenza GPL-3.0 che l'installatore gia' mostra; l'intestazione del crate `qso-native` dice che deriva da JTDX e WSJT-X.

## 0.11.319 - 2026-11-20

- Satelliti: l'etichetta del satellite in arrivo accorcia con i puntini un nome lungo (per esempio «RS-44 & BREEZE-KM R/B») e il conto alla rovescia resta sempre visibile (segnalazione #82).
- Avvio: se la finestra principale non si apre nemmeno dopo i quattro tentativi (WebView2 registrato ma la sua creazione fallisce, per esempio 0x80070578), Aurora mostra un messaggio nelle sei lingue che dice cosa fare (riavviare Windows, aggiornare o reinstallare WebView2) e offre di reinstallare WebView2; con «No» si chiude. Prima Tauri si fermava con un panic senza dire niente (rapporto della 0.11.300). Olandese e russo ricadono sull'inglese.

## 0.11.318 - 2026-11-20

- Satelliti, radio a due bande (IC-820H): con il ripiego «Trasmissione con due VFO» Aurora legge una volta per connessione quale banda sta su «Main» e quale su «Sub», e scrive la trasmissione sul VFO della sua banda e la ricezione sull'altro. Prima la coppia era fissa e, con ricezione 437 MHz e trasmissione 145 MHz, ogni frequenza finiva nella banda sbagliata e la radio la «ripiegava» (437,79 diventava 137,79 MHz). Provato solo con la radio finta e con il registro di Vladimir (#83), non con la radio vera.

## 0.11.317 - 2026-11-20

- FT8: con AutoTX spento, scegliere il messaggio 6 (CQ) e accendere Abilita Tx ora trasmette il CQ; prima Abilita Tx si spegneva da solo e non partiva niente (segnalazione #86, FT-710). Il CQ automatico a QSO finito resta solo con AutoTX acceso.
- Guida aggiornata: ingranaggio unico con Guida e Novita' nelle Impostazioni, rotore fuori dalla barra e «Mostra in home», etichetta dei satelliti opzionale, pallini e prova della trasmissione, differenza fra «Doppio clic: rispondi alla stazione» e la conferma di chiamata, WEFAX, cascata.

## 0.11.316 - 2026-11-20

- Diagnosi della trasmissione: a ogni trasmissione Aurora scrive nel registro il picco dell'audio mandato alla radio e lo stato del PTT letto dalla radio, e avvisa se l'audio e' praticamente muto o se la radio dice di essere in ricezione mentre Aurora trasmette (difetto segnalato dagli utenti di WSJT-X 3.3: PTT che scatta senza RF).
- Scheda Trasmissione: tre pallini (modo radio, audio, PTT), verdi, rossi o grigi, con la causa nel suggerimento.
- Impostazioni › Radio: «Prova senza trasmettere», che guarda CAT, modo radio, PTT, uscita audio e livello Pwr senza dare il PTT e senza mandare audio.

## 0.11.315 - 2026-11-20

- Rotore: tolto il pulsante «Rotore» dalla barra in alto (serve solo a chi ha un rotore). In Impostazioni › Rotore, nuovo gruppo «Mostra in home»: due caselle per mostrare la scheda del rotore nella pagina FT8 (pannello Stazione) e/o nella pagina PSK · RTTY · CW, e il pulsante «Apri la pagina del rotore» per la pagina completa.

## 0.11.314 - 2026-11-20

- Satelliti: l'etichetta del satellite in arrivo (e il suono in ogni pagina) e' ora un'opzione, spenta di fabbrica: Impostazioni › Modi › Satelliti › Inseguimento e rotore › Avvisi, e dalla campanella della pagina Satelliti. Spenta, avvisa solo la pagina Satelliti come prima.
- Satelliti: l'etichetta sta nello spazio libero in mezzo alla barra in alto (non piu' sopra il display) e un clic sceglie quel satellite e apre la pagina Satelliti.
- Locandina di aggiornamento: tolta la barra dell'avanzamento del download (resta nella schermata scura dell'installazione), bastano i pulsanti.

## 0.11.313 - 2026-11-20

- WEFAX: la frequenza scelta nel menu si ricorda e entrando nella pagina la radio ci torna; uscendo la radio torna alla banda di prima anche se la pagina e' stata ricaricata o il WEFAX era in una finestra a parte (la memoria ora e' nell'archivio del browser); se manca, si usa l'ultima frequenza FT8, mai 1,810 MHz.
- WEFAX: menu delle frequenze ancora piu' lungo (19 rem) e con carattere piu' piccolo, il nome della stazione si legge intero.
- Locandina di aggiornamento: tolta la striscia «NUOVA VERSIONE» sul lato destro; la stella «NUOVA APP» passa al suo posto.
- Cascata: divisore tra cascata e spettro piu' alto (14 px), maniglia piu' grande e area di presa piu' ampia, per ridimensionare con il mouse.

## 0.11.312 - 2026-11-20

- Conferma di chiamata: non compare piu' sul doppio clic delle righe delle liste dei decode (la stazione si vede sullo schermo); resta per le stazioni di «CQ e novita'» e delle DXpedition. Nuova casella, spenta di fabbrica, per chiederla anche sul doppio clic delle liste. Le caselle stanno in Impostazioni › Modi › FT8 · FT4 › Messaggi e filtri › Schermo.
- WEFAX: uscendo dalla pagina la radio torna alla frequenza di base della banda in cui era prima (non piu' su 1,810 MHz); menu delle frequenze piu' lungo e con carattere piu' piccolo.
- Il gruppo «PSK · RTTY · SSTV» riapre l'ultima pagina usata del gruppo (PSK, RTTY, CW, SSTV o WEFAX).
- Russo anche nell'installatore di Windows (17 testi e la pagina dei dati che escono dal PC) e nelle cartoline dell'agente nel tray (non provato con l'installatore vero).
- Temi scuri: i pulsanti che diventavano illeggibili al passaggio del mouse (sfondo blu scuro con testo scuro) hanno ora uno sfondo chiaro leggibile (nuovo `pulsanti-tema-scuro.css`, a livello `@layer`); non verificato a schermo pulsante per pulsante.
- Impostazioni: Guida e Novita' con il loro colore (verde e oro).

- Satelliti: **etichetta «satellite in arrivo»** nella barra in alto, visibile da ogni pagina (FT8, PSK · RTTY · SSTV, WEFAX, Stazione, Impostazioni...). Per i satelliti seguiti compare con il preavviso degli avvisi (di base 5 minuti) con il conto alla rovescia fino al sorgere, poi il tempo che manca al tramonto, e sparisce da sola 60 secondi dopo il sorgere; la ✕ la chiude per quel passaggio, un clic apre la pagina Satelliti. Il suono di preavviso ora arriva anche da altre pagine e dagli altri modi (con avvisi sonori spenti, niente). Gli avvisi girano in un solo motore alla radice dell'app, senza doppi suoni con la pagina Satelliti. Solo sul PC (issue #82).

## 0.11.311 - 2026-11-20

- Lingue: **russo** come ottava lingua (interfaccia, Guida, ultime 10 Novita' e descrizioni delle macro; le Novita' piu' vecchie restano in inglese). Traduzione fatta con l'AI, prima versione da far rivedere a un radioamatore madrelingua. Dizionario a parte (`app/src/i18n/ru/`), foglio `docs/traduzione-russa.csv` e script `export-ru.mjs` / `importa-ru.mjs`.
- Testi lunghi: il russo e' piu' lungo del 20-35%: nuovo `lingue-lunghe.css` (a capo, `min-width: 0`, ellissi con suggerimento) controllato a 1280, 1024 e 900 px nelle pagine principali.
- Locandina dell'aggiornamento: bollino a stella «NUOVA APP» (tradotto in ogni lingua).
- WEFAX: display di sola ricezione (frequenza, modo USB/LSB, led del segnale), cascata unica senza spettro, maniglia e ora, larghezze fisse nella riga in alto (niente allargamenti e restringimenti).

## 0.11.310 - 2026-11-20

- Aggiornamenti: all'avvio, se c'e' una versione nuova, si apre direttamente la locandina con tutte le novita' (tolta la finestrella «Vuoi aggiornare?» della 0.11.309).
- Barra in alto: sul PC un solo ingranaggio, che apre direttamente le Impostazioni (dove stanno anche Guida e Novita'); nella 0.11.309 ce n'erano due. Il telefono non cambia.
- WEFAX: modo, frequenze (carattere piu' piccolo), zoom, display e cascata stanno su una sola riga; sotto 1250 px vanno a capo.
- WEFAX: le frequenze delle stazioni meteo (fuori dalle bande dei radioamatori, da 1,6 a 30 MHz) ora si impostano davvero sulla radio (il comando `commands/frequency` accetta `receive_only`); nella pagina WEFAX non c'e' piu' il tasto TUNE: si riceve soltanto, non si trasmette mai.

## 0.11.309 - 2026-11-20

- Satelliti: nuova pagina «Inseguimento e rotore» con cursori e caselle (anticipo di base 60 s invece di 150, tolleranza, parcheggio facoltativo dopo il passaggio); con radio come l'IC-820H niente piu' raffica di comandi di split e modo; ripiego sperimentale a due VFO (spento di base); scelta dei modi di ricezione e trasmissione. Non provato con radio e rotore veri.
- Log: salvataggio ADIF automatico con interruttore (spento di base) e cartella a scelta, in Impostazioni › Log, cluster e servizi › File; il file `aurora_log.adi` nella cartella dei dati si scrive gia' a ogni QSO.
- Conferma prima di chiamare una stazione che non risulta nell'elenco dei decode recenti (interruttore acceso di base).
- Radio: protezione del trasmettitore dal ROS nella scheda Radio, di base 2,0 (prima 2,5), regolabile da 1,0 a 4,0 a passi di 0,1.
- Ora: la correzione automatica dell'orologio e' accesa di base (chi l'aveva spenta la trova accesa una volta sola) e riprova quando torna la rete; per cambiare l'ora di Windows serve avviare Aurora come amministratore.
- WEFAX: selettore piu' corto, display della radio e piccola cascata sulla stessa riga, comandi piu' compatti, voce WEFAX nel menu Modo di PSK·RTTY·CW.
- Guida e Novita' dentro le Impostazioni: l'ingranaggio apre direttamente le Impostazioni sul PC (il telefono non cambia); pagina Informazioni con i collegamenti in griglia; avviso dell'orologio leggibile con il mouse sopra.
- Bande aperte: tornano la bandierina e il nome del paese delle stazioni piu' lontane che ti ascoltano (il flusso in tempo reale di PSK Reporter non da' il paese: si ricava dal nominativo con cty.dat).
- Il messaggio che va in onda (Tx1..Tx6, testo e frequenza) si scrive nel registro, cosi' i pacchetti di assistenza mostrano chi si e' chiamato e quando.
- Crash all'avvio su Windows Insider: la finestra principale si riprova fino a 4 volte se WebView2 fallisce con 0x80070578 (non provato su Insider).

## 0.11.308 - 2026-11-20

- Satelliti: preavviso del rotore (minuti prima del passaggio, impostabile da 0 a 30, di base 5) con un suono suo e la scritta «il rotore si sposta verso N°» nella scheda «Doppler e rotore»; il rotore si muove da solo 150 s prima del passaggio e non parcheggia. Il suono si ascolta appena lo scegli. Le schede «Doppler e rotore» e «Informazioni» non hanno piu' spazi vuoti (CSS, non verificato a schermo).
- Contest: il Cabrillo usa i nomi ufficiali dei contest (per esempio JIDX-CW, CQ-WW-RTTY, ARRL-DX-CW) e dopo il salvataggio avvisa di QSO senza scambio, fuori dalle date o assenti.
- Contest: con la finestra delle date scaduta o non ancora iniziata, punteggio, doppi e Cabrillo contano i QSO dal momento dell'attivazione, come il log mostrato.
- Contest: nuove regole di proposta delle date (CQ WW RTTY, CQ WPX RTTY, ARRL DX CW e SSB, ARRL 10 m).
- Stazione del PC: si adatta alle finestre strette (testata, barra della cascata e titoli dei blocchi vanno a capo invece di tagliarsi a destra); il telefono non cambia.
- Correzione contro il panic «event handler is re-entrant» alla chiusura di una finestra: la posizione della finestra non si legge piu' dentro il gestore della chiusura (mitigazione, non provata: chi lo vede mandi il pacchetto di assistenza).

## 0.11.307 - 2026-11-20

- WEFAX: nuova pagina per ricevere le cartine meteo e isobariche in HF (facsimile meteo): visore che si adatta alla larghezza, 1:1 con scorrimento, zoom e segui l'immagine; comandi (Parti subito, Chiudi e salva, Scarta, IOC 576/288, 60/90/120/240 righe al minuto, filtro, modo manuale, correzione dell'inclinazione); cronologia con miniature e PNG; menu a tendina delle stazioni (NWS marzo 2025, DWD) per banda e frequenza, con la radio sulla portante in USB; pagina staccabile in una finestra per il secondo schermo. Solo ricezione, non provata con segnali reali.
- SSTV: entrando nella pagina la radio va sui 20 m (14,230 MHz).
- TUNE: un clic avvia sempre l'accordatura automatica e il tasto resta acceso (giallo) finche' non lo spegni con un altro clic.
- Aggiornamenti: all'avvio compare la finestrella «Vuoi aggiornare?» (Si, oppure X per rimandare al giorno dopo); l'icona in testata torna ogni giorno; il tray ripropone la cartolina a ogni avvio e ogni 6 ore finche' Aurora non e' aggiornata.
- Olandese: traduzione completa (202 voci).

## 0.11.306 - 2026-11-20

- Satelliti: se la radio non accetta lo split (per esempio l'IC-820H con Hamlib: «funzione non disponibile»), Aurora non lo riprova piu' ogni secondo (5000 tentativi in un'ora) e il Doppler della ricezione va avanti lo stesso; la frequenza di trasmissione si prova senza ripetere se fallisce, e l'errore resta scritto nello stato (segnalazione #72). Non provato con un'IC-820H.

## 0.11.305 - 2026-11-19

- DX Cluster: il primo cluster dell'elenco (IU3WJQ-7) se cade si riprova ogni 5-10 secondi (prima fino a 2 minuti, come gli altri): appena torna disponibile gli spot tornano a lui, perche' ogni spot sceglie di nuovo il primo collegato.
- DX Cluster: i quattro server di serie sono IU3WJQ-7 (`cluster.iu3wjq.com:8000`), HamQTH, Hamcloud e VE7CC (`ve7cc.net:23`); N2KI New York non e' piu' tra quelli di serie (resta nel catalogo). Chi ha gia' salvato la sua lista la ritrova.
- Display esteso (FT-2000) piu' compatto, 504 x 66 invece di 672 x 96: tolta la scritta del modo (FT8) e la lettura numerica dell'S-meter, «VFO-A» sopra la frequenza principale, «VFO-B» e il modo a sinistra della seconda frequenza, spazi vuoti tolti; in trasmissione l'S-meter diventa il misuratore della potenza e sotto compare la barra del ROS; TUNE a scatto (resta acceso finche' non lo spegni) anche qui; tilde davanti alla barra se l'S-meter e' stimato dall'audio.

## 0.11.304 - 2026-11-19

- TUNE: un clic avvia l'accordatura automatica e il tasto resta acceso (giallo) finche' non lo spegni a mano con un altro clic (in tutti i display; se la radio dice che l'accordatore e' inserito, il tasto e' acceso anche senza il tuo clic).
- DX Cluster: nome utente e password dei cluster restano memorizzati: un valore non valido nel file non riporta piu' alle impostazioni di fabbrica, si ripara quel valore e si tiene il resto, e prima di rimpiazzare il file se ne fa una copia (`dx-cluster.json.bak`).
- Testata: lo spazio sotto il display e' uguale a quello sopra (spostato di 5 px in basso).
- DX Cluster: di base (installazioni nuove o senza queste scelte salvate) il primo cluster e' «IU3WJQ-7» (`cluster.iu3wjq.com:8000`; se c'e' gia' nell'elenco, anche dei vecchi file, viene messo in cima e chiamato cosi') e gli spot partono dal cluster telnet, proprio da quello; se non e' collegato o non ripete lo spot (8 s) lo spot passa subito al cluster collegato successivo dell'elenco. Chi ha gia' salvato le sue scelte le ritrova. Il cluster chiede nome utente e password: finche' non li scrivi si passa ai successivi.

## 0.11.303 - 2026-11-19

- Radio non collegata: la scritta al centro del display si adatta sempre alla larghezza del display e al numero di caratteri della lingua (prima «RADIO NON COLLEGATA» si tagliava in «RADIO NON COL»); tolta dal disegno compatto la scritta piccola che spuntava sotto.

## 0.11.302 - 2026-11-19

- Display compatto della testata ridisegnato: piu' basso (52 punti, senza stiramento), senza spazio vuoto a destra con la disposizione unica; TUNE e' un pulsantino come RX e TX dentro il display, tra la frequenza e RX, sulla riga della barra in basso, giallo quando l'accordatore lavora; misuratore a 10 tacche uguali, largo come la colonna; in trasmissione il misuratore diventa quello della potenza e sotto c'e' la barra del ROS, ognuna con il suo testo (PWR e SWR) alla stessa altezza; in ricezione niente PWR e SWR. Con i due blocchi affiancati resta la scheda a destra. Visto in anteprima, non con una radio vera.

## 0.11.301 - 2026-11-19

- Display compatto della testata: RX e TX piu' piccoli e il misuratore ridotto; sotto, a destra, «PWR» e «SWR» (in trasmissione i valori, in ricezione un trattino); la scritta del modo (FT8) non c'e' piu' sul display.
- Impostazioni › Radio (CAT): due caselle nuove, accese di fabbrica, «In trasmissione leggi la potenza» e «In trasmissione leggi il ROS». Su alcune radio (Kenwood TS-850) ogni lettura di un misuratore diverso fa cambiare alla radio il selettore, con un «clic» in trasmissione: spegnendone una si legge una cosa sola (segnalazione #77). Il display non cambia. Spegnere il ROS disattiva la protezione che ferma la trasmissione con ROS alto. Non provato con un TS-850.
- Display della radio compatto (testata): la frequenza principale e' piu' bassa e sotto c'e' il VFO B in piccolo con il suo modo; la scheda di destra non ripete piu' le due frequenze e resta con TUNE.
- DX Cluster: la password si manda senza gli spazi ai bordi (copiata da una pagina se ne porta dietro; il cluster rispondeva «Sorry» e chiudeva, e lo spot dava 502).

## 0.11.300 - 2026-11-19

- Automazioni: Wait and Pounce non risponde piu' ai CQ delle stazioni escluse dal filtro (continente, paese, novita'...), come gia' valeva per chi chiama te; il registro dice quanti CQ ha escluso (segnalazione #81).
- Invia spot dal cluster telnet: se il cluster scelto per gli spot non e' piu' nell'elenco (tolto o aggiunto di nuovo con un altro indirizzo), lo spot parte dal primo cluster collegato invece di fallire con «non e' collegato».
- Invia spot: se lo spot non parte la finestra mostra il motivo vero (per esempio «il cluster ... non e' collegato») invece del solo codice «502 spot_failed».
- DX Cluster (Impostazioni): il LED di ogni server segue lo stato vero del collegamento (prima era verde per la sola prova di raggiungibilita' mentre «Stato dei collegamenti» diceva «non collegato»); le caselle nome utente e password sono piu' larghe; se il cluster chiude dopo l'accesso, lo stato riporta l'ultima cosa che ha scritto.
- DX Cluster: se il cluster risponde «Sorry» dopo l'accesso e chiude (nominativo o password rifiutati), lo stato dice «il cluster ha rifiutato il nominativo o la password» invece di «connessione chiusa dal server».

## 0.11.299 - 2026-11-19

- Impostazioni: scrivendo una password (per esempio quella del cluster telnet) con una pausa tra i tasti, Aurora salvava la password a meta' e la casella si svuotava mostrando «Password salvata» mentre si scriveva. Ora con il cursore in una casella password il salvataggio automatico aspetta, e salva appena si esce dalla casella. Vale per tutte le schede di Impostazioni.

## 0.11.298 - 2026-11-19

- Impostazioni › Aspetto: «Riporta tutte le finestre alla disposizione iniziale» (prima «Ripristina», che rimetteva a posto solo la pagina FT8 e non sempre). Chiede conferma, toglie tutte le disposizioni salvate (finestre di FT8, VHF, PSK, Satelliti, contest, cascata e riquadri in basso, colonne delle tabelle, finestre staccate; anche dal server delle preferenze) e ricarica la pagina: l'interfaccia riparte come dopo la prima installazione. Tema, lingua, nome e filtri restano. Non provato dal vivo.
- Ingresso audio: la scelta del dispositivo e la lettura dei suoi formati ora girano in un thread nuovo, con COM pulito; su alcuni PC (Windows 11, Realtek «Mixage stereo») l'ingresso non si apriva con «impossibile modificare il modo thread» (0x80010106). Non provato con quel PC.

## 0.11.297 - 2026-11-18

- Guida: tolti dall'elenco degli stili del display i tre stili non piu' selezionabili (Icom doppio ricevitore, Icom blu, LED essenziale), che comparivano come chiavi non risolte; tolte anche le loro voci dal dizionario olandese.

## 0.11.296 - 2026-11-18

- Scheda dei VFO piccola e a destra del display: VFOA e VFOB uno sotto l'altro, TUNE un pulsantino (prima una barra larga quanto la scheda). Non vale per FT-2000 e IC-7610, che hanno i VFO nel disegno.

## 0.11.295 - 2026-11-18

- Falsi messaggi dal rumore (radio spenta): i messaggi dei contest tipo RTTY Roundup dubbi (deboli, DT fuori misura) si scartano se nessuno dei due nominativi e' conosciuto, e quelli con due nominativi nascosti insieme (`<...> <...>`) sempre; prima l'elenco vuoto lasciava passare tutto e a radio spenta comparivano righe e falsi avvisi «DXCC nuovo». Tolti dalla scelta i display Icom doppio ricevitore, Icom blu e LED essenziale (chi li aveva passa a IC-7610 o LED).

## 0.11.294 - 2026-11-18

- Display a pannello unico (FT-2000, IC-7610, Icom doppio, Icom blu, LED essenziale): tolti tutti gli indicatori, i riquadri e i pulsanti che non corrispondono a un dato o a una funzione vera (ANT, ATT, IPO, preamplificatore, AGC, NB, NR, NOTCH, RIT/XIT, SPLIT, VFO, banda passante, barre decorative di ALC e ROS). Restano le frequenze del VFO A e, se la radio la da', del VFO B, il modo, gli stati RX/TX, l'S-meter in ricezione, la potenza e il ROS in trasmissione come lettura, e il tasto TUNE; i disegni sono piu' corti. Lo stile «Icom blu con banda passante» si chiama «Icom blu».

## 0.11.293 - 2026-11-18

- Display della radio piu' semplice: sotto il display restano solo la frequenza del secondo VFO (se la radio la da') e il tasto TUNE; tolti il riquadro PWR + SPLIT, la fila di indicatori (preamplificatore, ATT, AGC, NB/NR, guadagni, RIT/XIT, alimentazione) e le caselle di Impostazioni › Stazione › Radio che sceglievano cosa mostrare. In trasmissione Aurora legge dalla radio solo potenza e ROS (prima anche ALC, compressione, corrente e tensione): su molte radio, per esempio il Kenwood TS-850S, ogni lettura faceva cambiare alla radio il selettore del suo misuratore, con il «clic» del relais (segnalazione #77).

## 0.11.292 - 2026-11-18

- Radio all'avvio e alla chiusura: due caselle nuove in Impostazioni › Stazione › Radio, accese di fabbrica. «All'avvio riporta la radio all'ultima frequenza e al modo dell'ultima volta» (spenta, Aurora non sposta la radio all'avvio; segnalazione #73: la radio messa sui 1296 MHz tornava sui 2 metri) e «Alla chiusura riporta la radio com'era prima di aprire Aurora» (solo Hamlib, solo se la radio non trasmette).

## 0.11.291 - 2026-11-18

- Livelli audio di Windows, correzione della 0.11.290: dopo la prima trasmissione Aurora tornava a scrivere il volume di uscita della scheda (il motore richiama il livello prima di ogni trasmissione e il codice lo scambiava per una mossa del cursore). Ora il volume di Windows si scrive soltanto quando muovi tu il cursore Pwr (o c'e' un livello ricordato per la banda, se hai acceso la memoria per banda); le chiamate di routine non lo toccano.

## 0.11.290 - 2026-11-18

- Pagina CW, RTTY e PSK: con Aurora BIGScan spento la finestra di ricezione e trasmissione non si riduce piu' a una striscia (aveva un allineamento che le toglieva l'altezza); segnalazione #75.
- Livelli audio di Windows: Aurora non li cambia piu' da sola. All'avvio e prima di ogni trasmissione il volume di uscita della scheda non viene piu' riscritto con il valore salvato del cursore Pwr: il cursore prende il livello che Windows ha gia' (lo legge soltanto) e Aurora scrive il volume solo dopo che hai mosso tu il cursore. Cosi' un altro programma (WSJT-X) trova la scheda come l'aveva lasciata. Il livello di registrazione si cambia soltanto con il cursore o con AUTO, spento di fabbrica.
- Schermi stretti (1280 x 800, 1366 x 768): la dimensione dell'interfaccia si adatta da sola alla larghezza (da 65% a 100%) e arriva fino al 60% con Ctrl -, con il pulsante «Adatta» in Impostazioni › Aspetto; la griglia della pagina FT8 rimisura l'altezza (niente striscia vuota in fondo); Comandi con i pulsanti in griglia e allineati; selettore del modo uguale a quello di banda, senza «MHz» e con la freccetta visibile; con lo schermo stretto il display della radio e' compatto (frequenza, potenza, ROS, TUNE) e gli altri stili non si scelgono; tolti i tre display quasi quadrati; il display compatto non mostra piu' la scritta dei dati estesi spenti.
- Impostazioni › Aspetto › «Finestre della pagina FT8»: casella per spostare e ridimensionare le finestre e pulsante «Ripristina»; l'indirizzo con `?vista=desktop` forza la pagina a finestre anche con il browser che simula un dispositivo a tocco.

## 0.11.289 - 2026-11-17

- PTT acceso e spento a fine QSO (#71): quando l'ultimo messaggio del DX (il suo 73) viene decodificato dopo l'inizio del periodo e il QSO risulta finito, la trasmissione gia' partita (di solito l'RR73) si lascia finire, invece di fermarla dopo un secondo; non ne parte nessun'altra. Come WSJT-X: la fine automatica del QSO (`cease_auto_Tx_after_QSO`, `0x14025d290` in `wsjtx.exe`) spegne solo l'invio automatico con `auto_tx_mode(false)`; l'interruzione immediata (`on_stopTxButton_clicked` → `requestTxStop` → `stopTx`) e' solo di «Halt Tx». Halt e le altre cause (watchdog, DX che risponde a un altro) fermano subito come prima.
- Pacchetto di assistenza: dell'interfaccia si dicono anche i valori numerici del layout salvato (larghezza e proporzione delle finestre, colonne), le misure dei riquadri della pagina aperta e l'ultima pagina di lavoro (il pacchetto parte spesso dalle Impostazioni).
- Comandi (finestra a se'): piu' altezza per i pulsanti (tolto il filetto sopra la riga, meno spazio sopra i pulsanti) cosi' il bordo inferiore di «Log QSO», «Canc DX» e degli altri non si taglia.

## 0.11.288 - 2026-11-17

- Icom piu' vecchie con Hamlib (IC-756PRO): la radio non restava sul VFO A dopo il riavvio perche' Aurora, con «Leggi anche gli altri dati» acceso, leggeva il VFO B con `get_vfo_info` e Hamlib, che con queste radio non sa dire su quale VFO sta (`v`: funzione non disponibile), passava al VFO B e non tornava indietro (la prima lettura, 183 ms di traffico sulla seriale, era l'unico comando di Aurora che toccava il VFO: lo ha mostrato la traccia del pacchetto di assistenza). Ora il VFO B non si legge piu' con `get_vfo_info` quando la radio non dice su che VFO e'; resta la frequenza dello split dove c'e'.

## 0.11.287 - 2026-11-17

- Radio senza modo dati in Hamlib (Icom IC-756PRO e famiglia 756): con «Modo scritto nella radio» su «Dati» Hamlib rifiuta il modo dati e Aurora ripiegava scrivendo USB, togliendo la radio da USB-D (che Hamlib legge come «USB»). Ora, se la radio e' gia' in USB, il modo non si riscrive e l'USB-D scelto sulla radio resta; se e' in un altro modo (per esempio LSB) il ripiego su USB serve ancora.
- Pacchetto di assistenza completo (schema 2): oltre al registro porta, sotto `diagnostica/`, la traccia dei comandi mandati alla radio con le risposte e i tempi (`cat-comandi.log`), le impostazioni e lo stato della radio con il VFO (`radio.json`), il PC, l'audio e il motore (`ambiente.json`), l'ambiente dell'interfaccia con gli ultimi errori della pagina (`interfaccia-*.json`) e un riassunto del registro con gli avvisi che si ripetono, i riavvii e i tempi di decodifica (`problemi.txt`). Niente dati personali. Vedi `docs/pacchetto-assistenza.md`.
- Hamlib: il VFO letto dalla radio si accetta solo se e' un nome di VFO (VFOA, VFOB, Main...); prima una risposta rimasta in coda da una lettura scaduta (con l'IC-756PRO, «0.133333») veniva presa per un VFO e la protezione del VFO mandava `V 0.133333` alla radio.

## 0.11.286 - 2026-11-17

- Radio spenta: il tentativo di collegamento al CAT che fallisce si scrive nel registro al primo tentativo e poi ogni 30 (circa 5 minuti), non piu' a ogni tentativo ogni 10 secondi (quasi 5.000 avvisi al giorno per PC riempivano i rapporti).
- Olandese: dizionario aggiornato (voci nuove e voci uscite dalle Novita'); le due prove sull'olandese tornano verdi.
- Primo avvio: se il nominativo e' gia' salvato ma il motore acceso non lo ha ancora (si legge solo all'avvio), l'avviso dice di chiudere e riaprire Aurora invece di dire che il nominativo manca.
- Avvio con Hamlib: Aurora guarda su quale VFO sta la radio prima e dopo aver riportato frequenza e modo dell'ultima volta; se e' cambiato da solo (IC-756PRO: dopo il riavvio la radio andava sul VFO B) la rimette dov'era e lo scrive nel registro.
- Attivita' di banda: i km sono centrati nell'altezza della riga, alla stessa altezza del paese (stavano piu' in alto).
- Radio con Hamlib (Icom come l'IC-756PRO): leggere il VFO B per il display esteso non lascia piu' la radio sul VFO B; se la lettura ha cambiato il VFO, Aurora la riporta dov'era. Non provato su una radio vera: se dopo un riavvio la radio va ancora sul VFO B, servono il pacchetto di assistenza e le impostazioni.
- Log del contest: due colonne nuove, «Scambio inv.» e «Scambio ric.» (seriale, stato o sezione), accese di base e scelte con la matita. Lo scambio ora si salva anche nel log interno (nuove colonne, i QSO gia' registrati restano com'erano e non lo mostrano). Segnalazione #75.
- Impostazioni › Radio: cercando una marca (per esempio «icom») la tendina elenca tutte le radio di quella marca, non solo le prime 12 (prima l'IC-756PRO e molte altre restavano nascoste).
- Primo avvio: finche' la guida («Chi sei», audio, radio) e' aperta non compaiono gli avvisi della stazione, in particolare «Nel motore manca il tuo nominativo» mentre lo si sta scrivendo.
- Vista SSB (log, Inserisci QSO, DX Cluster): le finestre hanno lo stesso aspetto di quelle del contest e della pagina FT8, con il bordo viola e la barra del titolo sfumata.
- «Spot DX» in tema chiaro: al passaggio del mouse il testo resta scuro e leggibile (quello colorato del contest resta bianco su fondo colorato).

## 0.11.285 - 2026-11-17

- Stesso contenuto della 0.11.284 con un numero di versione nuovo: le copie installate con una delle compilazioni di prova della 0.11.284 non si aggiornavano da sole (stesso numero), cosi' l'aggiornamento automatico le porta alla compilazione pubblicata.


## 0.11.284 - 2026-11-17

- Contest, impaginazione standard: in SSB (log, Inserisci QSO e Paesi DXCC, DX Cluster e Statistiche, Punteggio e ritmo, moltiplicatori in fondo) e in CW/RTTY/PSK (log, Ricezione sopra Trasmissione, Inserisci QSO, Paesi DXCC, Statistiche, Punteggio e ritmo, Aurora BIGScan sopra il DX Cluster, Cascata e moltiplicatori) la disposizione di partenza e' quella scelta dal proprietario; spazio tra le schede di 6 px, barre del titolo e bordi come le finestre della pagina FT8, «Inserisci QSO» alto quanto il contenuto con il nome del contest a destra.
- Contest in CW e RTTY: scheda «Aurora BIGScan» (tutte le stazioni della banda), che si accende dal menu Vista.
- Contest, log: totale QSO, «Mostra tutto il log», ricerca e matita sulla stessa riga; la matita sceglie le colonne del log del contest (scelta a parte, prima non faceva nulla); niente barre di scorrimento in cluster e log; secondo riquadro tolto dalle schede di Ricezione e Trasmissione.
- Contest, DX Cluster: «Spot DX» a sinistra con fondo colorato, poi la ricerca per nominativo; lo stato dei server («Aurora riceve gli spot da N server su M») e' nel pannello dell'ingranaggio.
- Contest, Statistiche: tolta la scritta «Punteggio» doppia, la riga dei punti per i moltiplicatori sta accanto al numero grande. Tasti macro piu' alti di 6 punti.
- Contest inclusi (in cartella): date dell'edizione (Inizio e Fine UTC), ore di lavoro, numero di partenza, incremento automatico e macro si cambiano e si salvano anche se il contest e' incluso: il core le tiene a parte in `contest/sovrascritture/<id>.json` senza toccare la cartella (le regole restano in sola lettura), con il pulsante «Ripristina i valori del contest»; la finestra del contest usa subito le nuove date; l'avviso sotto l'inserimento ha tre testi (non ancora iniziato con la data, scaduto, non impostato)
- Contest, scheda DX Cluster: niente linguetta «DX Cluster» in alto; la ricerca per nominativo sta al suo posto (occupa lo spazio libero e si restringe) accanto a «Spot DX» e all'ingranaggio; l'ingranaggio apre un solo pannello con «Filtri» (Banda, Modo, Spotter, «Solo nuovi») in alto e «Opzioni del cluster» sotto, e un numero sull'ingranaggio dice quanti filtri sono accesi
- Contest: con un contest attivo la pagina dei modi testuali (SSB, CW, RTTY, PSK) e' a schede spostabili e ridimensionabili come i Satelliti (angolo e maniglione di larghezza, «Blocca la disposizione» e «Ripristina disposizione», disposizione salvata per contest e per vista): Inserimento QSO, Log, DX Cluster, Punteggio e ritmo, Statistiche (tabella con media e riga del totale), una scheda per tipo di moltiplicatore a griglia di caselle con i punti colorati delle bande e, in CW, RTTY e PSK, ricezione, trasmissione e cascata; le schede si aprono gia' della misura giusta. In CW prima non c'era nessuna vista del contest.
- Contest, impostazioni: la finestra e' una sola ma per ogni contest le voci che non gli servono sono grigie e non modificabili («Non previsto da questo contest»): modi (CW, fonia, digitali), bande, moltiplicatori per banda, zone CQ/ITU, scambio, QTC, doppi si ricavano da come e' fatto il contest (dichiarazione della cartella `contest.toml` o regole `[Score]` dei vecchi `.contest`, funzione `voceAttiva`). Per i contest in cartella regole e contatori sono in sola lettura, con il regolamento in un riquadro e il pulsante «Copia nella mia cartella»; `GET /api/v1/contest-testo/voce/{id}` porta anche `dichiarazione` (bande, modi con limiti, categorie, doppi, edizione calcolata, Cabrillo).
- Contest a cartella: ARRL International DX-CW e DX-SSB migrati in `contest/` (regole 2.0 lette sul PDF ARRL, date 2026 e 2027 dal calendario, prove da due punti di vista, stazione W/VE e stazione DX); rispetto ai vecchi `.contest` ora i QSO contano solo nel modo del fine settimana, le bande WARC non sono ammesse, il doppio e' per banda e i territori KH6 e KL contano come paesi DXCC.
- Contest e log (richiesta #75, «Nothing in the contest log»): se il log rifiutava il QSO (di solito con la banda sconosciuta, radio senza CAT e nessuna frequenza) i campi tornavano com'erano e non compariva nessun messaggio, come se Invio non facesse niente. Ora l'esito negativo si vede sempre: avviso rosso con il motivo («QSO non salvato: la banda non e' nota... Scegli la banda con i pulsanti delle bande») nella riga di inserimento del contest e nella barra del log classica (CW, RTTY, PSK), finche' si cambia nominativo, si salva o si preme Esc. Senza la frequenza della radio il QSO usa la banda scelta con i pulsanti delle bande, e la riga di inserimento mostra «Banda: 10 m».
- Contest (richiesta #75, UBA/ARRL): nella riga di inserimento SSB compare una casella separata ed etichettata per il terzo elemento dello scambio ricevuto («Club (sezione UBA)», «Stato / provincia», altrimenti «Sezione / stato / club»), solo quando il contest ha un moltiplicatore `exch` e il nominativo digitato lo deve dare (`if:` delle regole: nell'UBA solo le stazioni belghe); il core lo dice con il campo `exch_atteso` di `/contest-testo/ammesso`, calcolato con le stesse regole del punteggio. Il QSO si registra come «numero sezione» (`003 ACC`), il punteggio e il Cabrillo non cambiano. La propria sezione / stato / club si scrive per contest nelle impostazioni del contest («La mia sezione / stato / club») e si manda dopo il numero (`001 ACC`) solo nei contest in cui la propria stazione la deve dare; il numero progressivo continua a contarsi dal numero, non dalla sezione.
- Satelliti: la mappa si muove e si ingrandisce in modo fluido: il disegno non passa piu' dallo stato di React (un solo ridisegno per fotogramma, qualita' ridotta in movimento e rifinitura a riposo, solo la parte visibile della foto), rotella piu' pronta (circa 12% a tacca, punto sotto il cursore fermo), zoom logaritmico anche nelle animazioni, trascinamento senza ritardo; strumentazione dei tempi con `localStorage['aurora.sat.perf']='1'` o `window.__satMapPerf = true`.
- Hamlib: se la radio non scrive il modo nel VFO di trasmissione ne' sa copiare A=B (`RPRT -1`, `-4`), Aurora lo ricorda per la sessione e non ritenta a ogni cambio di banda: una sola riga di informazione al posto degli avvisi «copia A=B non riuscita» nei rapporti; gli errori veri (porta, timeout) restano avvisi.
- Installatore: se la cartella `hamlib` vecchia non si riesce a togliere dopo i 4 tentativi (antivirus che scansiona i file, PC lento) la si rinomina in `hamlib.vecchia` (poi `hamlib.vecchia2`...`9`), con un avviso nel registro, e l'installazione continua con la `hamlib` nuova pulita invece di fermarsi; le `hamlib.vecchia*` si tolgono a ogni installazione e nella disinstallazione; i file delle risorse che non si scrivono si riprovano fino a 3 volte con 2 s di pausa.
- Contest a cartella: Aurora legge le cartelle `contest/<nome>/` (`contest.toml`, regole del punteggio, regolamento, elenchi, macro, prove) e le usa come i `.contest`, senza cambiare punteggio, riga di inserimento e Cabrillo. Le date dell'edizione si calcolano dalla regola (ARRL 10 metri: 12-13 dicembre 2026), le cartelle incluse sono nell'installatore in sola lettura e quelle dell'utente (`contest` nei dati) le sostituiscono per nome; le API dei contest aggiungono `origine`, `schede`, `scambio` e `regolamento` e la copia nella propria cartella. Un controllo automatico verifica le cartelle e le loro prove: ha trovato che nelle regole di ARRL 10 l'Alaska era `KL7` invece di `KL` (il prefisso del database dei paesi)
- Cambio modo: l'avviso «la radio non si e' spostata su una frequenza» dice il modo vero (CW, RTTY...) e non sempre «PSK», e aggiunge il motivo che manda il CAT.
- Satelliti in tema chiaro: l'orologio e' una pastiglia scura con le cifre verdi, leggibile.
- Pagina dei modi testuali in tema chiaro: la barra sopra la finestra di ricezione (copia, salva, svuota, pausa, cerca) e' chiara e si legge, non piu' scura.
- Vista contest: «Blocca la disposizione» e «Ripristina disposizione» sono due icone all'estremo destro della barra dei menu; schede molto piu' strette (minimo 2 colonne); niente cascata ne' barra di stato in basso con un contest; l'etichetta «TRASMISSIONE» non compare piu' due volte; il regolamento nelle impostazioni rende grassetto, codice e link.

## 0.11.283 - 2026-11-17

- DX Cluster: nuovo filtro «Digi» nel Modo che raccoglie tutti i modi digitali (FT8, FT4, WSPR, JS8, RTTY, PSK, JT65, Q65...); gli spot che dicono solo «digi» o «digital» hanno il modo DIGI invece di restare senza modo, cosi' il filtro li trova e non spariscono scegliendo un modo.
- Satelliti: zoom automatico della mappa quando un satellite entra nell'area (AOS) con ritorno alla vista intera alla LOS; modo a scelta nel riquadro «Avvisi» (Spento, Area del satellite, Stazione e satellite, Segui il satellite); zoom a mano con rotella, pizzico e pulsanti «+», «−» e «Vista intera», trascinamento anche in verticale.
- Satelliti: nuova mappa di base «Terra (satellite NASA)» (foto di giorno, luci delle citta' di notte con crepuscolo morbido; «Mappa semplice (vettoriale)» resta a scelta, confini degli Stati sulla foto a richiesta) e selettore «Zoom su un paese…» sulla mappa, con tutti i paesi nella lingua dell'interfaccia e «il mio paese» in testa.
- Macro: il colore dei tasti si sceglie per tema (chiaro e scuro indipendenti); nel tema chiaro i tasti hanno colore pieno e bordo visibile, come nello scuro.
- Satelliti in tema chiaro: messaggi di stato (radio non collegata, in vista) e orologio leggibili.

## 0.11.282 - 2026-11-17

- PTT che non si spegne: scala di tentativi (subito, 0,2, 0,5, 1, 2 s, poi ogni 5 s) con altre vie dal terzo tentativo (secondo `T 0`, riapertura del CAT, RTS/DTR); banner fisso con suono finche' il PTT non e' spento; se la radio o il profilo cambiano con il PTT acceso il comando non arriva alla radio sbagliata e, dopo l'ultimo tentativo, resta un avviso persistente di PTT abbandonato.
- Logger32 e programmi collegati via UDP: lo Status dice «decoding» solo mentre il decoder lavora (come WSJT-X), cosi' la mappa si ridisegna a fine tornata; la spia «canale occupato» del display radio segue lo stesso stato.
- Satelliti: le schede si stringono molto di piu' (minimo 2-3 colonne e 2-3 righe, il contenuto scorre dentro la scheda).
- DX Cluster in tema chiaro: le etichette UP/QSX dello split sono bianche su marrone scuro, leggibili anche sulle righe gialle.
- Antivirus: se mancano file di Aurora (`dist\index.html`, Hamlib, `cty.dat`) una barra lo dice con il nome dell'antivirus, l'elenco dei file, «Ripristina Hamlib» e il link alla Guida; nuova sezione della Guida sull'esclusione delle cartelle in Windows Defender; nuovo endpoint `GET /api/v1/health/files`.

## 0.11.281 - 2026-11-16

- Satelliti: avvisi all'AOS con anello e lampo sulla mappa, suoni a scelta (Campanella, Radar, Arpeggio), preavviso e LOS, per i satelliti spuntati o solo per quello scelto.
- Satelliti: schede spostabili e ridimensionabili come in una dashboard (griglia a 12 colonne, angolo e maniglione di larghezza, «Blocca/Sblocca» e «Ripristina disposizione»); disposizione di partenza in ordine: cartina a sinistra con i due passaggi affiancati sotto, le schede principali piccole a destra.
- Satelliti: la cartina si ridimensiona dall'angolo mantenendo le proporzioni; stella rossa con il nominativo al posto di «Stazione»; legenda Sole/Luna dentro la mappa; la scelta della mappa e «Aggiungi una mappa…» passano nelle Impostazioni.
- Satelliti: la casella decide quali satelliti si vedono (nessuno spuntato = nessun satellite sulla mappa); spuntando se non c'e' una scelta il satellite diventa quello scelto; elenco con gli spuntati in cima, senza contorno azzurro.
- Satelliti: testata compatta (ora, avvisi, aggiorna, impostazioni), schede e tabelle piu' piccole, tabelle dei passaggi come griglie spostabili.
- Guida: pagina Satelliti riscritta (scelta dei satelliti, schede spostabili, avvisi all'AOS, stella con il nominativo, scelta della mappa nelle Impostazioni).

## 0.11.280 - 2026-11-16

- PSK, RTTY e CW: la finestra RX non resta piu' una striscia (la proporzione RX/TX sta fra un quarto e quattro quinti, un valore salvato troppo piccolo viene ignorato, il doppio clic sulla linea di separazione la ripristina) e la finestra TX si vede come finestra, con etichetta «Trasmissione» e una linea in alto.
- SSB: la riga «Inserisci QSO» e' piu' compatta (caratteri da 16 a 20 px, campi bassi, nome e QTH piu' larghi, cinque campi su un solo rigo) e le etichette sono corte e leggibili («RST inv.», «RST ric.», «Seriale inv.», «Seriale ric.») nelle sette lingue.

## 0.11.279 - 2026-11-16

- Nome, QTH e locatore del nominativo si compilano da soli da QRZ.com o HamQTH (se la ricerca e' configurata in Impostazioni › Servizi in linea) nella riga di inserimento SSB e nel pannello QSO di CW, RTTY e PSK; il testo scritto a mano non viene mai sovrascritto, cambiando nominativo i valori automatici vengono sostituiti o svuotati.
- Guida Logger32: nella sezione «Se non va» una voce sul server UDP primario (una sola voce sulla porta 2237, niente doppioni in Integrazioni) e sul controllo «Block callsigns worked before» della mappa.

## 0.11.278 - 2026-11-16

- DX Cluster: la riga DXpedition gialla ha tutti i testi interni scuri e leggibili (prima paese, commenti e ora erano chiari sul giallo); paese e commenti delle altre righe nel colore pieno.
- Contest in SSB: il log del contest riparte da zero (solo i QSO della gara); doppi e moltiplicatori contano dentro la gara; «Mostra tutto il log» / «Solo il contest»; il log si aggiorna subito dopo ogni QSO.
- Scheda «Statistiche» sempre visibile nella vista SSB, per contest: tabella per banda, moltiplicatori su totali, ritmo, tempo trascorso e rimanente, QSO per ora.
- Impostazioni del contest: date di inizio e fine validate con proposte per CQ WW DX, CQ WPX e JIDX; numero da inviare con incremento automatico; suggerimenti (zona CQ, ITU, prefisso) e auto grab.
- QSO precedenti per banda del nominativo digitato; riquadro «Prefisso lavorato / moltiplicatori».
- JIDX CW e SSB: date, nome e modi validi corretti; lo scambio inviato resta da impostare.

## 0.11.277 - 2026-11-16

- Aggiornamento: la finestrina «Aggiornamento di Aurora» resta aperta fino a quando la finestra di Aurora risponde (la prima volta dopo un aggiornamento WebView2 e l'antivirus possono metterci anche un minuto), con «Avvio Aurora…»; l'avviso «Aurora aggiornata» compare a finestra pronta.
- Rapporti: un avvio lento (oltre 20 s) manda un rapporto dell'area «avvio» con l'indicazione se e' il primo avvio dopo un aggiornamento, una volta per versione; nel contesto c'e' il nome dell'antivirus.
- SSB: vista a tre colonne (log a sinistra, «Inserisci QSO» su un rigo al centro, DX Cluster a destra); colonne ridimensionabili con le maniglie (doppio clic le ripristina). Con un contest la riga mostra il seriale inviato (progressivo automatico) e ricevuto, il punteggio, i moltiplicatori e gli avvisi DUPE e nuovo moltiplicatore (#75); il log segna DUPE e moltiplicatori.
- SSB: pulsanti di banda a destra delle macro (le bande scelte nelle Impostazioni); un clic porta la radio alla prima frequenza di fonia del piano IARU Regione 1.
- Macro: ingranaggio della barra con Barra singola o Barra multipla (4 righe: F1-F12, Ctrl, Shift, Ctrl+Shift); «Carattere dei pulsanti macro…» con anteprima; Vista › Righe delle macro (1, 2, 3, 4, Automatico).
- Menu: il menu Contest è sempre nella barra (tolta la voce da Vista); nei modi SSB le voci che servono solo ai modi digitali sono grigie con la spiegazione; la voce Log di Vista fa apparire e sparire il log anche in SSB.
- Rotore: scheda più piccola, trascinabile e ridimensionabile; display accanto alla rosa dei venti; pallina di stato (rossa spento, verde acceso) con spiegazione; clic o trascinamento sulla rosa sposta il rotore; direzioni predefinite dietro il pulsante ≡; ingranaggio con gradi a mano, ±2/±10, DX corto e lungo, Park. Tolte le scritte «nessuna stazione DX» e «rotore non acceso».
- Guida: nuova sezione Logger32 (mappa UDP: la UDP BandMap si apre con Ctrl+J, porta 2237, registrazione automatica, diagnosi) (#76).
- Nominativo: il riquadro con nome, paese e azimut non resta piu' appeso; si chiude da solo se il mouse esce dalla finestra, si cambia finestra, si scorre o si preme Esc.
- Elenchi: le righe con sfondo chiaro (QSO in corso, mio nominativo giallo o ciano) hanno tutte le celle in colore scuro leggibile al posto dei grigi.

## 0.11.276 - 2026-11-16

- Antivirus: i rapporti dicono quale antivirus e' installato; se dopo un aggiornamento o all'avvio mancano file del programma (quarantena dell'antivirus) parte un rapporto dell'area «antivirus», contato per antivirus sul servizio dei rapporti.
- Satelliti: elenco unico dei prossimi passaggi di tutti i satelliti spuntati (24 o 48 ore, il primo in alto, clic per sceglierlo).
- Rotore: spostamento minimo (di base 2°) e correzione dell'azimut per i satelliti; nuovo collegamento a PSTRotator via UDP (solo invio dei comandi, la posizione non si legge).

## 0.11.275 - 2026-11-16

- Rapporti: la chiusura di Aurora per l'aggiornamento (icona del vassoio tolta, `taskkill` che non la chiude) non manda piu' un falso pacchetto «crash».
- Aggiornamento: mentre Aurora e' chiusa per installare la versione nuova (dall'app o dall'agente nel tray) una finestrina sempre davanti dice cosa succede (chiusura, installazione, riapertura) con una barra che scorre; a fine aggiornamento un avviso di Windows conferma «Aurora aggiornata» con la versione.

## 0.11.274 - 2026-11-16

- Modi testuali: modo SSB nel menu Modo per il log e i contest in fonia (#74). Niente decodifica ne' testo trasmesso (si parla al microfono, macro e Invio avvisano), RST di base 59, la radio non si sposta sul piano dei modi testuali; i QSO contano come fonia nei contest (Cabrillo PH). Guida aggiornata.

## 0.11.273 - 2026-11-15

- Installatore: se la cartella scelta non si puo' scrivere (per esempio Program Files senza diritti di amministratore su un PC aziendale) propone la cartella dell'utente invece di fermarsi a meta'; se Aurora resta aperta durante l'aggiornamento chiede di chiuderla e di riprovare.

## 0.11.272 - 2026-11-15

- Modi testuali: menu Opzioni › Auto CQ con Avvia, Ferma, Testo… (macro AutoCqText) e Pausa… (secondi fra due chiamate, salvati).

## 0.11.271 - 2026-11-15

- Macro: tutti i comandi delle macro funzionano, nessuno viene piu' saltato. Nuove famiglie: dati del corrispondente e del QSO precedente (ACALL, PREVNAME, PREVCALL, PREVRSTS, QSOBEFORE...), testo selezionato nella finestra RX (SELCALL, SELNAME...), frasi automatiche e saluti in sette lingue (INTQRZ, INTAGNNR, GM/GE/GN...), ora e data con il formato, QSO e log (INCNRR, CLEARNRR, SENDSPOT, WKD...), modo e ricevitore (LOCK, INV, FILTER, `<SET BW:250>`, TUNE...), CAT (CATCMDHEX, CATWAIT...), WinKeyer (WKTEXT, WKHEX), rotore (ROTORCMD), finestre e testo, audio (STARTRECORD, REPLAY, `<WAVE:...>`, DTMF), file e script (FILE, INIFILE, RANDOM, SCRIPT), SSTV (PIC, SSTVMODE), macro dentro una macro (`<F1>`, fino a 10 livelli) e il `?` che chiede il valore se manca.
- `<GRABCALL>`: l'ultimo nominativo ricevuto nella finestra RX entra nel QSO e il `<CALL>` della stessa macro lo usa subito.
- Guida delle macro: tutti i comandi divisi per famiglia, con spiegazione ed esempio in sette lingue; tabella completa in `docs/macro-comandi.md`.
- Comandi che chiedono parti che Aurora non ha (packet, DDE, MFSK, Hell, KiwiSDR) fanno la cosa piu' vicina o avvisano una volta; EXEC ed EXT restano esclusi: Aurora non avvia programmi esterni.

## 0.11.270 - 2026-11-15

- Macro dei contest: `<PREVNRS>` ripete lo scambio mandato nell'ultimo QSO del log, `<QSOBEFORETIME>` e `<QSOBEFOREDATE>` dicono ora e data del QSO gia' fatto con quella stazione (dal log del contest attivo).
- Regole dei contest completate: fattori di potenza dello Stew Perry, turni di UA2 QSO Party, Open Ukraine e R3A Cup, bonus UBA per i QSO con il Belgio, doppio notturno UK/EI, area 0 del SAC, punteggio banda per banda dell'IPA, moltiplicatore per 4 bande dell'Alessandro Volta, California QSO Party (tetto 58, QSO fra non californiani esclusi), potenza dell'ARRL Field Day.
- Statistiche del contest: la griglia mostra anche i moltiplicatori per stazione e quelli calcolati dagli script.

## 0.11.269 - 2026-11-15

- Copia di sicurezza automatica: alla prima apertura del giorno Aurora copia impostazioni, log dei QSO, macro e contest in `copie-automatiche` (cartella dei dati) e tiene le ultime 28; password e chiavi restano fuori. Prende il posto dei vecchi file `Backup.bat` lanciati dalle macro.
- Macro: i comandi `<EXEC:...>` si tolgono dai file delle macro all'avvio (prima se ne tiene una copia in `macro/prima-di-togliere-exec`) e dalle macro dei contest: Aurora non avvia programmi esterni.

## 0.11.268 - 2026-11-15

- Macro: i comandi che Aurora non esegue (`<EXEC:...>`, `<MACROS:...>` e gli altri) si saltano in silenzio, senza un avviso a ogni pressione del tasto.
- Contest dei modi testuali: punteggio vero dai regolamenti anche per altri 60 contest (CQ WW DX, CQ WPX CW e SSB, CQ 160, ARRL DX CW e SSB, ARRL 10 m, ARRL Field Day, IARU HF, IOTA, WAEDC, ARI, All Asian, JIDX, RDXC, UBA, OK-OM, HA-DX, YO DX, RSGB, RDA e altri): ora 89 dei 90 contest hanno le regole del loro regolamento (resta generico solo «DX Expedition», che non e' un contest), con le fonti in `docs/contest-regole.md`.
- Tolti 59 contest non piu' organizzati o senza un regolamento recente (ultima edizione prima del 2024, sito chiuso o contest sospeso); si riaggiungeranno se tornano.

## 0.11.267 - 2026-11-15

- Contest dei modi testuali: punteggio vero dai regolamenti per 30 contest (CQ WW RTTY, CQ WPX RTTY, WAE, BARTG HF e Sprint, ARRL RTTY Roundup, RAEM, SARTG, Russian WW Digital/PSK/RTTY, Ukrainian DX DIGI, Open Ukraine RTTY, DL-DX, SP DX, OK DX, EA RTTY e PSK63, XE RTTY, Alessandro Volta, SCC, JARTS, TARA, Makrothen, YU DX, Poland BPSK63, ARR PSK63, UBA PSK63), ognuno con la sua sezione `[Score]` nel file `.contest` e le fonti in `docs/contest-regole.md`.
- Sezione `[Script]` nei file `.contest` per le regole speciali, in un linguaggio chiuso (niente file, rete o programmi, limiti di tempo e memoria); RAEM usa lo script. Uno script sbagliato mostra l'errore e si torna alle regole `[Score]`.
- Finestra delle statistiche del contest: ritmo, QSO non ammessi, moltiplicatori nuovi, griglia banda per moltiplicatori con quelli mancanti; la riga dell'inserimento dice se il nominativo e' ammesso, doppio e quanto vale.
- Importa ed esporta un contest (pacchetto `.zip` con il file `.contest` e le sue macro) per condividerlo con altri.
- 14 contest nuovi con le loro macro (Eurasia Championship, GACW, IAFA, IGRY WW RTTY, Jakarta RTTY, PDC, RTTYOPS WW, TRC DIGI, UCC Party, UN DIGI, Ukrainian RTTY Championship, YB DX, YB DX RTTY, ZHAS); macro di RAEM e SARTG New Year migliorate.
- Macro: `<EXEC:...>` riconosciuto e ignorato con un avviso chiaro, Aurora non avvia programmi esterni.
- Macro dei modi in file `.macro` con le schede «Comuni» e «Solo per questo modo».
- CW: il filtro di ricezione si vede sulla cascata.
- Trascinando le barre Rx/Tx sulla cascata non compare piu' «Risposta non inviata».
- Informazioni su tre colonne su schermo largo.
- Guida: «Creare e condividere un contest».

## 0.11.266 - 2026-11-15

- Le Impostazioni si aprono e si salvano solo dal PC dove gira Aurora: da telefono o da un altro dispositivo le loro pagine tornano alla pagina principale con un avviso, e le scritture delle impostazioni (motore, audio, orologio, cluster, frequenze, aggiornamenti, lista dei desideri) sono accettate solo dal PC. Il telefono continua a trasmettere e ricevere come prima.
- SSTV: il pannello a schede di «Componi e trasmetti» e' largo al massimo 440 px accanto all'anteprima, non piu' tutta la pagina.
- Club Log: un token che non comincia con `cl_` viene rifiutato anche quando si salva fra i dati segreti.
- README senza Gen.Msgs, che nell'interfaccia non c'e'.

## 0.11.265 - 2026-11-15

- Aggiornamenti: l'installazione non parte piu' da sola e la locandina non si apre da sola (prima, a pacchetto pronto, dopo 5 secondi Aurora si chiudeva per installare anche durante un QSO): avvisano la cartolina del tray e la barretta in testata, si installa solo premendo «Installa».
- Browser o telefono collegati ad Aurora: non riscrivono piu' le impostazioni e i filtri del PC all'apertura e non accendono da soli la ricezione SSTV o dei modi testuali (tasto «Ascolta»); il PC principale si riconosce da com'e' collegato, non dalla larghezza della finestra.
- `POST /commands/band` con `mode` cambia davvero il modo del motore (prima la radio andava sulla frequenza FT8 ma il motore restava in FT4).
- CW: «TX = RX» e' ora un interruttore: acceso, la velocita' di trasmissione segue quella della stazione ricevuta; - e + lo spengono.
- SSTV: pagina «Componi e trasmetti» con anteprima a sinistra e quattro schede a destra (Foto, Ritocchi, Livelli, Modelli), senza scorrere la pagina.
- CW veloce: corretto un errore all'inizio della sequenza.
- Intestazione «by IU3WJQ».
- README e Guida allineati al programma: Impostazioni ad albero in 5 famiglie piu' Informazioni, Filtro ±60 Hz (±290 in Hound, in FT8), QSO a log quando parte RR73 o 73, AutoTX e doppio clic, 23 contest FT8/FT4 piu' il personalizzato e 135 contest dei modi testuali, Impostazioni apribili solo dal PC.

## 0.11.264 - 2026-11-15

- CW: «Ricevitore CW: preciso / veloce» nella pagina del modo, veloce di base: le lettere compaiono in grigio dopo circa mezzo secondo (prima 1,25 s) e il ricevitore preciso le conferma o corregge; testo finale invariato.
- Aurora BIGScan RTTY apre anche la stazione debole accanto a una forte (conferma con testo proprio, trattenuto finche' non e' sicura): sulla registrazione di prova la stazione vicina passa da 0 a 239 caratteri letti, con le stesse 17 stazioni su 26 e senza canali falsi in piu'; «CQ DE» di nuovo letto giusto quando il primo carattere e' incerto.
- Display della radio: PWR e SPLIT in un solo riquadro compatto, uguale in tutti gli stili, allineato in alto al display.
- SSTV: istogramma dei livelli veloce (aggiornato ogni 100 ms) in una striscia bassa come nei programmi classici, cursore di correzione piccolo; tolto lo spettro verde.
- CW: tasti - e + sulla velocita' di trasmissione nella barra in basso.
- Pannello Aurora BIGScan: la maniglia sotto cambia solo la sua altezza, non piu' quella delle finestre RX/TX.
- Pagina Informazioni di nuovo in tre colonne anche con lo schermo in scala.

## 0.11.263 - 2026-11-15

- WinKeyer (K1EL WK2, WK3 e compatibili WKUSB, WKmini) nel CW dei modi testuali (#66): uscita «WinKeyer» accanto all'audio, macro e finestra TX mandano il testo al manipolatore, avanzamento dalla sua eco, Esc e macro che riparte svuotano il buffer, paddle con precedenza. Impostazioni in Stazione › WinKeyer: porta, stato e firmware, velocita' o potenziometro, Farnsworth, peso, rapporto, compensazione, first extension, autospace, contest spacing, PTT lead/tail e hang time, modo e inversione del paddle, sidetone e nota, tasto «Prova» (VVV). Vedi `docs/winkeyer.md`.
- SSTV, sintonia come nei programmi classici: istogramma dei livelli con le lineette di sincronismo (1200), nero (1500) e bianco (2300), cursore di correzione a passi di 6,25 Hz (±200 Hz) che ridisegna subito l'immagine, «Sintonia giusta» o di quanto spostare il VFO; AFC continuo che segue il segnale anche se si gira il VFO durante l'immagine; tolto il riquadro «Rx 1200»; nuova sezione della Guida «Come sintonizzare un segnale SSTV».
- SSTV: compositore con Foto di sfondo a sinistra, anteprima al centro e Livelli a destra; barra di avanzamento e conferme nello stile di Aurora.
- RTTY: lettura del carattere intero (start, bit, stop di durata variabile, silenzio) nella finestra RX: con una stazione forte vicina errori da 39,9 a 19,8 % sul banco, ritardo 0,23 s.
- Display della radio: PWR e SPLIT in un solo riquadro; pannello Aurora BIGScan allungabile con una maniglia sotto.
- Dopo un cambio di frequenza fatto da Aurora la testata e la cascata seguono di nuovo la radio dopo 1,2 s invece di 8.
- La radio non salta piu' fra VFO A e VFO B durante il polling Hamlib (#67); in Hound, senza split della radio, l'avviso dice dove impostarlo (#69); una stazione MSHV in multi-stream non e' piu' segnata Fox (#68); il selettore del colore nelle Impostazioni si clicca di nuovo (#70); microfono di nuovo funzionante su macOS (PR #65).

## 0.11.262 - 2026-11-15

- QTC del WAE DX Contest nei modi testuali: F12 manda e F11 riceve le serie, con le regole del DARC (fra continenti diversi in RTTY, dai non europei agli europei in CW/SSB, al massimo 10 per stazione), punteggio con i QTC e righe QTC nel Cabrillo; comandi macro `<QTCSEND>` e `<QTCREAD>`.
- Ricevitore RTTY: lo squelch conta un carattere solo se c'e' davvero la portante (caratteri falsi nei silenzi e coi crepitii a zero sul banco); Aurora BIGScan RTTY sceglie la velocita' dal ritmo dei cambi fra i toni (il QTC di una stazione a 45,45 baud non esce piu' storto) e scambia mark e space con la radio in LSB.
- Ricevitore CW: tono giudicato su pezzi piu' lunghi e pause adattate insieme al pugno: nominativi letti giusti da 716 a 759 su 938 sul banco (tasto a mano da 39 a 61), nessun carattere falso sul solo rumore.
- Cascata come in WSJT-X (finestra lunga sulla FFT e potenza vera del canale): tracce FT8 continue invece che a puntini.
- Display della radio di nuovo visibile con S-meter e dati in piu' (#55, #60: restava largo zero); tasto SPLIT sotto PWR che spegne lo split subito; niente lente con lo split acceso; pulsante CAT accanto ad Auto per collegare e scollegare la radio.
- Frequenza della radio piu' reattiva (letture Hamlib ogni 100/200 ms, stato inviato al cambio) e in testata mai una frequenza vecchia: quella a mano vale solo senza CAT.
- Modi testuali: nel selettore delle frequenze solo le bande accese, piu' piccolo e chiaro; frequenze riscontrate col piano IARU Regione 1 del 2020; misure delle finestre ricordate per modo; cascata allargabile con una maniglia; macro premuta durante la trasmissione che riparte subito; SSTV nella tendina dei modi.
- SSTV: durata accanto a ogni modo in colonne allineate, foto di sfondo e livelli a sinistra con anteprima piu' piccola, foto rimpicciolibile fino al 10% con Ctrl + rotellina e tasto Adatta, conferme nella finestra di Aurora.
- La finestra RX della pagina FT8 si sposta di nuovo insieme al Log; invio a Club Log piu' robusto con messaggi d'errore chiari; avviso dei 115200 solo per le Icom che li vogliono (#63).

## 0.11.261 - 2026-11-15

- Ricevitore RTTY: lo squelch si apre dal primo carattere affidabile (molto meno rumore stampato fra una trasmissione e l'altra: errori nei silenzi da 10,6 a 3,0 %); Aurora BIGScan RTTY con finestra che scorre ogni mezzo secondo, spostamento e velocita' per canale e limite di carico rispettato anche dai ricevitori.
- Ricevitore CW: confine fra pausa di lettera e di parola ricalcolato e pugno tarato sul banco di prova: col tasto a mano errori quasi dimezzati (17 -> 9 %), nominativi letti giusti da 693 a 716 su 938.

## 0.11.260 - 2026-11-14

- CAT Hamlib: lettura veloce della sola frequenza (160 ms mentre si gira il VFO, 300 ms da ferma), anche su seriale: display, cascata e BIGScan seguono la manopola.
- Barra delle macro: di nuovo 4 righe visibili, tasti F1-F12 solo sulla prima (senza scorciatoie Ctrl e Shift), scritta F piu' leggibile; macro spostabili col clic tenuto e trascinamento, con Annulla.
- Guida alle macro a due colonne con categorie a colori; pagina delle macro nelle Impostazioni a gruppi per riga di tasti; ricerca nell'elenco dei contest; tendina dei modi dalla barra in basso; numero e scambi del contest solo con un contest attivo; icone in BIGScan; riga del QSO nuovo colorata nel log.

## 0.11.259 - 2026-11-14

- Modi testuali: barra delle macro con una sola riga F1-F12 (tolte le righe Ctrl, Shift e Ctrl+Shift, l'ingranaggio e la voce del menu Vista); Guida aggiornata.

## 0.11.258 - 2026-11-14

- Contest dei modi testuali: punteggio dal vivo (QSO, punti, moltiplicatori), statistiche per banda, esportazione Cabrillo; la cattura dello scambio non prende piu' il proprio numero.
- Aurora BIGScan RTTY: canali nati storti spostati sulla stazione vera (trovate le deboli accanto alle forti), fine parola dopo 1 s di silenzio, verifica alla prima lettura certa dopo CQ; ritardo mediano da 9 a 6 s.
- Split: registro di ogni comando di split di Aurora e avviso quando la radio va in split da fuori; Doppler dei satelliti solo con la pagina Satelliti aperta.
- Niente falsi rapporti di blocco con la finestra in secondo piano.

## 0.11.257 - 2026-11-14

- Modi testuali: menu Contest (Vista › Menu Contest) con 135 contest in file `.contest` modificabili, macro e domini; il contest attivo regola doppi, numero progressivo, macro e cattura dello scambio.
- Macro: ripremendo un tasto mentre trasmette la macro riparte da capo senza staccare il PTT; tasto F nell'angolo dei pulsanti.
- Finestra di trasmissione unica con menu del tasto destro (Pulisci tutto, Taglia, Copia, Incolla); filtro BPF ben visibile sulla cascata.
- Aurora BIGScan: suggerimenti su ogni elemento, testo breve sul nominativo della cascata, tolta l'opzione «nel mio Cluster».
- Guida alle macro su una riga per comando; maniglia della cascata sopra il bordo.
- macOS: Hamlib universale compilato dai sorgenti (la 0.11.256 era senza pacchetto per Mac).

## 0.11.256 - 2026-11-14

- Macro verificate una per una e Guida alle macro nel menu Aiuto; Pausa e Cerca nella finestra RX; `<TXE>` aspetta la fine del segnale.
- Aurora BIGScan: modo DXpedition, testo decodificato sulla cascata, spot dal tasto destro, meno falsi CQ; spot della rete RBN e server spot locale.
- CAT: modo del VFO di trasmissione in split, split DX non piu' rimesso da solo alla riconnessione, ripiego su USB senza modo dati (PR #58); riapertura su pagina, frequenza e modo.
- Issue #56, #59, #60, #61; correzioni HRDLOG.NET.

## 0.11.255 - 2026-11-14

- Contest: DUPE solo per i QSO della gara, segni NEW/B/M/BM/MULT, `<QSONR>` che riparte da 001, QSO dei modi testuali nel log del contest; macro `<IGNOREBEFORE>` e `<PERIOD>`.
- BIGScan RTTY piu' rapido; display della radio acceso quando la radio risponde (#55); HRDLOG.NET.

## 0.11.254 - 2026-11-14

- Aurora BIGScan piu' affidabile (chi chiama CQ non sparisce, letture parziali, piccoli spostamenti della radio); macro di contest `<QSONR>`, `<NRS>`, `<NRR>`; `<TX>`/`<RX>`/`<RXANDCLEAR>`; barra sopra la finestra RX; maniglie uniformi.

## 0.11.253 - 2026-11-14
- **RTTY: testo che scorre**: i caratteri sicuri escono uno alla volta invece che a fine parola (ritardo medio da 807 a 368 ms), e un a capo perso mentre il ricevitore taceva torna all'inizio della trasmissione seguente: niente piu' righe attaccate.
- **RTTY: AGC della radio**: quando il guadagno cala insieme al rumore accanto ai toni il ricevitore si riadatta dopo 1 bit invece di 3 (scenario «AGC che pompa»: errori da 24,4 % a 19,7 %).

## 0.11.252 - 2026-11-14
- **CW di tutta la banda piu' leggero**: i canali con il segnale forte usano meno ipotesi (CPU con 30 stazioni da 16% a 14% di un core, stessa qualita').
- **Niente piu' PowerShell**: Aurora non avvia piu' `powershell.exe` nascosto, che alcuni antivirus (Bitdefender) segnalano fino a mettere in quarantena il programma dopo l'aggiornamento. Porte seriali, schede audio, rete, firewall, icona del tray, WebView2 e aggiornamento usano direttamente le API di Windows; «Consenti Aurora» passa da `netsh`, l'aggiornamento da una copia di aiuto di Aurora stessa.
- **Aurora BIGScan (CW e RTTY)**: nelle pagine di CW e RTTY, a destra della cascata, le stazioni della banda lette con sicurezza in una griglia a colonne fisse (nominativo con il suo colore, frequenza, WPM e S/N in CW, CQ), una riga per nominativo e solo nominativi verificati; pulsante «Aurora BIGScan» nella barra in alto per accenderlo o spegnerlo, separato per CW e RTTY. Il RTTY entra nella decodifica di tutta la banda (`band_rtty`).
- **CW di tutta la banda**: il canale nuovo ascolta gli ultimi 2,5 s e non perde l'inizio della stazione (30 stazioni: errori da 8,9% a 7,0%); i frammenti di un nominativo («OH2AB» accanto a «OH2ABC», dagli spazi inventati del tasto a mano) non si mostrano.
- **CW di tutta la banda, stazioni veloci fra due vicine**: la stima del rumore non si fa ingannare dalle stazioni a ±100 Hz su tutti e due i lati (con 30 stazioni a 113 Hz: nominativi da 23 a 30 su 30, caratteri sbagliati da 17,7% a 8,9%, CPU da 18% a 15% di un core; una stazione a 30 WPM fra due vicine da 69% a 8% di errori).
- **RTTY, salti di guadagno**: quando l'AGC della radio o un fading piatto abbassano il segnale di colpo il ricevitore riporta subito i livelli dei toni alla scala nuova invece di perdere caratteri per circa 16 bit (AGC che pompa: CER medio da 29,3 a 24,6 %, flutter da 59,7 a 56,8 %).
- **RTTY, meno caratteri strani a squelch spento**: un cancello interno sulla probabilita' dei caratteri toglie la spazzatura sul rumore e fra una trasmissione e l'altra senza togliere testo vero (solo rumore: da 182 a 18 caratteri al minuto; CER medio da 26,35 a 26,02 %).
- **RTTY, AFC**: misura l'errore in hertz sul tono acceso e corregge solo se mark e space sono d'accordo: aggancia un segnale fuori di 20 Hz in 0,7 s invece di 9-14 s, aggancia fino a 40 Hz e anche i segnali deboli, segue una deriva di 3 Hz/s e non si fa tirare da una stazione accanto (portante a 30 Hz: CER da 66 a 41 %).

## 0.11.251 - 2026-11-13
- **Impostazioni allineate**: i controlli (menu, pulsanti, colori, bandiera della lingua) partono a sinistra sotto la loro etichetta, non piu' centrati o spinti a destra.
- **Esporta e importa ADIF solo in «File ADIF»**: tolto il doppione da «Programmi collegati».
- **VFO B delle Yaesu senza `get_vfo_info`** (per esempio FT-2000 con Hamlib): se Hamlib non da' il VFO B, Aurora legge frequenza e modo del VFO di trasmissione in split, cosi' il display della radio lo mostra.
- **Server del DX Cluster leggibili**: nome e indirizzo dei server in caratteri piu' grandi.
- **Club Log col token**: in Impostazioni › Invio dei QSO › Club Log basta incollare il token personale creato in Club Log › Settings › API (comincia con `cl_`); niente piu' email, password e chiave API dello sviluppatore. «Prova» controlla davvero il token senza inviare QSO. Il vecchio metodo resta per chi lo usa; se c'e' il token vale il token.
- **Messaggi di HRDLOG.NET nella lingua dell'interfaccia**, come quelli di Club Log; con nominativo o codice rifiutati il messaggio ricorda che serve il codice «Upload code» del profilo, non la password, e una risposta che non si capisce mostra il suo inizio.

## 0.11.250 - 2026-11-13
- **Radio collegata da sola agli avvii successivi**: al primo collegamento riuscito fatto a mano (Hamlib, TCI, OmniRig, Cat4OM, FT-991 Link) si accende «Collega la radio all'avvio di Aurora» e viene salvata, una volta sola: chi poi la spegne la ritrova spenta; «Scollega», l'avvio forzato e il ricollegamento dopo un guasto non la toccano. Prima restava spenta e chi aveva una SunSDR in TCI doveva premere «Connetti» a ogni avvio.
- **Errori di ClubLog nella lingua dell'interfaccia**: lo stato dei servizi porta anche un codice stabile (`clublog_denied`, `clublog_rejected`, `clublog_retry_http`...) e i valori da inserire; l'interfaccia lo traduce in sei lingue e, per un codice sconosciuto, ripiega sul testo scritto dal core. Prima l'esito di ClubLog compariva sempre in italiano.
- **Spot dal cluster telnet**: in Impostazioni › DX Cluster si sceglie da dove parte lo spot di «Spot DX», il sito DXSummit (come prima, lo spot resta su DXSummit) o il cluster telnet collegato (comando `DX`, entra nella rete dei cluster); lo spot via telnet conta come riuscito solo quando il cluster lo ripete. Accanto a ogni server «Nome di accesso» (nominativo, anche con SSID) e «Password», mandata solo quando il cluster la chiede e mai rimandata all'interfaccia.
- **Azimut e distanza nel riquadro del nominativo**: passando il mouse su un nominativo (messaggi decodificati, DX Cluster) il riquadro mostra anche «Azimut 123° · 4567 km» dalla propria stazione, con il locatore del messaggio o, se manca, quello della ricerca; sempre, anche con «Mostra azimut» spento; la distanza segue km o miglia.
- **Verifica degli spot su DXSummit**: si chiedono a DXSummit gli spot della stazione DX; senza filtro rendeva solo gli ultimi 50 del mondo (circa un minuto) e uno spot vero poteva risultare «non pubblicato».

## 0.11.249 - 2026-11-13
- **Spot verificati su DXSummit**: dopo l'invio Aurora controlla per un minuto e mezzo l'elenco pubblico di DXSummit; lo stato del servizio dice «spot pubblicato» quando lo spot c'e' davvero, oppure «accettato ma non pubblicato» (prima bastava la risposta «200» di DXSummit, che non garantisce la pubblicazione).

## 0.11.248 - 2026-11-13
- **Titolo della finestra**: «Aurora — Multimode Ham Radio Station 0.11.248 By IU3WJQ - Tiziano Cassone»; tolta la firma dalla barra in fondo, dove ora volume dei messaggi, icone dell'audio e del tema e ora UTC stanno tutti a destra.
- **«Nuovo log vuoto»** spostato nella pagina Log e servizi, con la spiegazione del log interno di Aurora, attivo fin dalla prima installazione; il pannello Log vuoto mostra «Ancora nessun QSO in questo log» invece dell'invito a configurarlo.
- **«Tune» e «Log QSO» nei Comandi sempre visibili**: prima erano nascosti di base (si accendevano in Impostazioni) e nessuno li trovava; si riaccendono una volta per tutti, poi resta la scelta dell'utente.
- **Log vuoto**: il pannello Log mostra le intestazioni delle colonne e, sotto, «Aggiungi QSO» (finestra per registrare un QSO a mano) e «Importa un file ADIF»; prima c'era solo il riquadro «Il log e' vuoto».
- **DX Cluster, durata degli spot**: c'e' anche 45 minuti nella scelta «Gli spot spariscono dopo».
- **Radio spenta**: al centro di ogni display una scritta grande «⏻ RADIO SPENTA» (in tutte le lingue) che si adatta alla misura del display; tolta la scritta piccola che si accavallava agli strumenti PO e SWR.
- **Notch ben visibili**: i notch sono di un verde fluo; «Togli i notch» ha larghezza fissa e compare solo con almeno un notch.
- **Pannello Comandi**: i pulsanti vanno a capo invece di tagliarsi.
- **Cascata FT8**: la frequenza del mouse e' centrata tra le due linee.

## 0.11.247 - 2026-11-13
- **Notch, passabanda e AFC vincolato in PSK·RTTY·CW**: Ctrl+clic sulla cascata mette un notch (30 Hz, da 10 a 100 Hz trascinando il bordo; si sposta trascinandolo, il tasto destro lo toglie, «Togli i notch» li toglie tutti), quanti se ne vogliono; tagliano oltre 60 dB prima del decodificatore e della ricerca di tutta la banda e non si salvano (si tolgono al cambio di banda o frequenza della radio). «BPF» accanto ad AFC accende un passabanda stretto intorno alla ricezione (larghezza secondo il modo). L'AFC non esce piu' da ±15 Hz in PSK31 (±30 PSK63), meta' spostamento in RTTY, ±50 Hz in CW, non entra nei notch e si ferma quando il segnale sparisce. In split la ricezione si sposta ora con Maiusc+clic. Nuove rotte `GET`/`PUT /api/v1/digi/notches`, campi `passband_on` e `passband_hz` nelle impostazioni.
- **Display della radio spento ben visibile e che non sparisce piu'**: con la radio spenta il display e' grigio e si distingue bene, e non scompare piu' con Cat4OM, TCI o FT-991(A) Link.
- **DX Cluster della pagina principale**: «Spot DX» e la rotella delle opzioni stanno a destra nella barra del titolo, non piu' sopra la tabella.

## 0.11.246 - 2026-11-13
- **Ricerca nella Guida come in un lettore PDF**: le parole trovate sono evidenziate (quella corrente in arancione), sotto la casella «3 di 12» e i pulsanti ▲▼ per saltare da una all'altra (anche Invio e Maiusc+Invio).
- **Display della radio spento con la radio spenta**: quando la radio non risponde il display diventa scuro come quello vero, senza frequenza, S-meter e TX rimasti dall'ultima lettura o mossi dal rumore dell'audio, e si illumina quando la radio torna; «Spegni split» sta a sinistra del display e non compare con la radio spenta.
- **«Log QSO» anche per chi ascolta (SWL)**: senza un QSO in corso della sequenza il pulsante apre la finestra di registrazione gia' compilata con la stazione DX (nominativo, locatore, frequenza, modo, ora); prima non salvava nulla ma mostrava lo stesso l'avviso «Log QSO». L'avviso ora dice «QSO con … salvato nel log», in tutte le lingue, e solo quando e' salvato davvero.
- **Nuovo log vuoto**: in Impostazioni › Log, cluster e servizi › File ADIF il pulsante «Nuovo log vuoto» apre un avviso con il numero di QSO, l'invito a esportare prima l'ADIF e due scelte (Annulla e' quella predefinita): tenere il log attuale, copiato e verificato in `logbook-archivio-AAAAMMGG-HHMMSS.db` accanto al file, oppure cancellarlo con una seconda conferma rossa in cui si scrive la parola. Senza riavvio; mai durante una trasmissione o con Enable Tx acceso; solo dalla rete di casa.
- **«Accendi» con Cat4OM**: la casella c'e' anche con Cat4OM e all'avvio Aurora chiede a Cat4OM di accendere la radio (prima con Cat4OM la radio si spegneva alla chiusura ma non si accendeva, perche' la porta e' di Cat4OM e Aurora non ci puo' scrivere).
- **«Accendi» sulle Yaesu (FT-2000)**: durante l'accensione la linea RTS resta alta (come fa Hamlib per queste radio con «CAT RTS» acceso); prima era bassa e la radio ignorava il comando, cosi' si spegneva via CAT ma non si accendeva.
- **DX Cluster della pagina principale come in PSK·RTTY·CW**: «Spot DX» passa dalla barra dei filtri alla barra del titolo, accanto alla nuova rotella «Opzioni del DX Cluster» (clic singolo o doppio, rotore verso la stazione, durata degli spot, colonne); le opzioni sono le stesse della pagina PSK·RTTY·CW.
- **Attivita' di banda a colonne**: titoli e linee della griglia ben visibili come nel DX Cluster; le colonne (ora, dB, DT, Hz, messaggio, paese, etichetta) si spostano trascinando il titolo, si allargano dal bordo (doppio clic: adatta al contenuto) e si ripristinano col tasto destro; ordine e larghezze restano ricordati.
- **Maniglia di «Segnali» in PSK·RTTY·CW** ben visibile, e le finestre RX e TX si stringono fino in fondo.
- **Maniglia sul bordo destro delle finestre RX/TX** (PSK·RTTY·CW) per cambiarne la larghezza senza spostare log e DX Cluster.
- **Pulsanti evidenziati**: tutti i pulsanti hanno il bordo azzurro e l'alone al passaggio del mouse.
- **Sottovoci delle Impostazioni a «linea guida»**: le pagine di un ramo si leggono come un elenco con la linea di raccordo.

## 0.11.245 - 2026-11-13
- **Spia di salute della stazione** in alto a destra, prima dell'ingranaggio (e nell'intestazione del telefono): verde, ambra o rossa secondo CPU di Aurora, tempo di decodifica, audio, CAT e orologio; passando il mouse i numeri, con un clic la finestra «Salute della stazione» con cosa fare, il grafico degli ultimi 10 minuti e, se la decodifica sfora spesso, la proposta di accendere «PC lento». Nuova rotta `GET /api/v1/health/resources`.
- Avviso «segnale in ingresso debole»: non compare piu' all'apertura, solo se dura 90 secondi; avvisi della stazione leggibili (fondo pieno, bordo colorato per gravita').
- PSK·RTTY·CW: con la scheda del rotore accesa log e DX Cluster restano nella colonna di destra invece di finire sotto le finestre.
- **Impostazioni dal menu**: la voce «Impostazioni» apre sempre la pagina Informazioni; il ramo di un modo si apre dall'ingranaggio della sua pagina.
- **Avvisi e tooltip leggibili**: il tooltip del commento nel DX Cluster e gli avvisi in basso a destra hanno fondo bianco e testo scuro (leggibili in tema chiaro e scuro); l'avviso di ingresso debole non compare in trasmissione ne' mentre la radio accorda dopo TUNE.
- **Falsi crash**: le righe innocue che WebView2 scrive alla chiusura (e l'errore del riavvio dopo l'aggiornamento) non contano piu' come crash; prima ogni aggiornamento o spegnimento del PC mandava un pacchetto «crash».
- **Tabella delle frequenze con una riga non valida**: si tolgono solo le righe sbagliate (copia intera in `frequencies.json.prima`) invece di perdere tutta la tabella dell'utente.
- **Menu delle Impostazioni a «tasselli»**: voci piu' grandi con fondo e bordo del loro colore.
- **Scheda della DXpedition leggibile nel tema scuro**: testi chiari e stato in pillole piene.
- **TUNE dal display**: la scritta TX si accende mentre la radio accorda (circa 6 s; con TCI finche' la portante e' accesa).
- **«Spegni split» sempre visibile** accanto al display: grigio in simplex, acceso con la radio in split.
- **DX Cluster**: i pulsanti della barra hanno il bordo azzurro e l'alone al passaggio del mouse.
- **Avvisi a comparsa** larghi quanto il testo (non piu' sempre a tutta larghezza).
- **Database di Log4OM**: il messaggio d'errore dice il motivo vero e il file scelto (segnalazione #51).

## 0.11.244 - 2026-11-13
- **Separatore fra i periodi ben visibile** nell'Attivita' di banda e nella finestra RX: una fascia sottile del colore d'accento con l'ora UTC del periodo e una riga piena, nei temi scuro e chiaro e con la dimensione del testo scelta; acceso di base nelle installazioni nuove. «Separatore sottile fra i periodi» nelle Impostazioni (Schermo) riporta il filo di prima (segnalazione #38).
- **Le mie trasmissioni nella finestra RX durante il QSO**: ogni riga Tx del QSO compare quando parte, nell'ordine giusto con le decodifiche; prima, finche' il QSO era in corso, restava visibile solo l'ultima (nella riga ferma in cima) e le altre comparivano tutte a QSO finito (segnalazione #42).
- **«Spegni split» accanto al display della radio**: compare quando la radio e' in split (trasmette sul VFO B) e la riporta in simplex sulla frequenza di ricezione, qualunque cosa l'abbia accesa (spot «UP», split di FT8, la radio stessa o un altro programma); mai durante una trasmissione.
- **Frequenze CW, SSTV, RTTY e PSK** dai piani di banda dell'ARI (HF dal piano IARU Regione 1, dal 6 m in su dal piano ARI): in CW una frequenza dentro il tratto CW e i centri di attivita' QRS e QRP in HF, i centri di attivita', l'EME e il meteor scatter in VHF, UHF e microonde (fino a 24 GHz); SSTV a 3735 e 7165 kHz in Regione 1 e 433,400 MHz in 70 cm; PSK31 anche a 2,3 GHz.
- **Schede dei DXCC nuovi**: al massimo due insieme (con un log nuovo quasi tutto e' nuovo e quattro schede coprivano mezza pagina) e sotto c'e' «Spegni questi avvisi», che le spegne senza cercare la casella nelle Impostazioni.
- **Aggiornamento in un solo giro**: dopo «Aggiorna» Aurora scarica la versione nuova con la barra, si chiude insieme all'agente nel tray, installa e solo alla fine si riapre, una volta. Prima l'agente nel tray apriva Aurora solo per farle installare l'aggiornamento (si apriva, si richiudeva, installava e si riapriva), Aurora la riaprivano in due (l'installatore e lo script) e, con un'installazione lenta, lo script la riapriva vecchia a meta' installazione. Con Aurora chiusa ora aggiorna l'agente stesso; due richieste ravvicinate non avviano piu' due installatori; se l'installazione non riesce si apre l'installatore con le sue finestre invece di Aurora vecchia.
- **Manuale completo**: la Guida spiega ora ogni pagina delle Impostazioni (famiglia › pagina › riquadro, una riga per ogni casella, campo e tendina), tutte le pagine e i pannelli, i menu e i tasti rapidi di PSK · RTTY · CW e SSTV, il telefono e l'agente nel tray, con un capitolo di domande frequenti (per esempio come spegnere gli avvisi del DXCC nuovo, cambiare lingua e testo, l'indirizzo CI-V delle Icom in decimale, il gruppo dialout su Linux, i QSO rimandati ai log); corretti percorsi e dettagli non piu' veri; olandese completo; `docs/copertura-guida.md` e' la tabella che dimostra la copertura.
- **Avviso di aggiornamento nella lingua giusta**: il riquadro dell'aggiornamento e la locandina mostrano le novita' nella lingua di Aurora; se non e' scelta, in quella di Windows; se manca, in inglese (prima arrivava sempre l'inglese). Anche i testi del riquadro, senza una lingua scelta, seguono Windows invece di partire in italiano.
- **PTT non spento, messaggio**: quando il CAT cade durante lo spegnimento del PTT l'avviso e il registro dicevano «PTT non spento: PTT: PTT non spento: …»; ora la causa compare una volta sola.
- **Solo il modo in uso consuma**: lasciando la pagina SSTV o PSK · RTTY · CW l'ascolto (con tutta la banda) si spegne quando nessuna pagina lo usa piu' (finestra principale, finestre staccate, telefono; una finestra chiusa senza salutare esce da sola dopo 90 s), salvo «Ascolto acceso all'avvio»; la trasmissione in corso non si ferma. I satelliti calcolano e scaricano i dati delle orbite solo con la loro pagina aperta o con Doppler o rotore accesi (non piu' all'avvio). Le forme dei nominativi per il CW di tutta la banda non si contano piu' anche in FT8. L'SSTV spento non manda piu' il suo stato a ogni client ogni 0,7 s. Misure in `docs/prestazioni-motore.md`.
- **Modalita' «PC lento»** (Impostazioni › Modi › FT8 · FT4 › Decodifica, «PC lento: automatico / sempre / mai»): sui PC che faticano DX Cluster, DXpedition, PSK Reporter, ricerca dei nominativi, elenco LoTW, dati dei satelliti, controllo degli aggiornamenti e pulizia dello storico aspettano la fine della decodifica (al massimo 30 s), cosi' audio e decodifica non perdono tempo. In automatico si accende dopo 3 periodi su 10 oltre il 70% del tempo, 3 blocchi audio persi in 10 minuti o con 2 processori o meno, e si spegne dopo 20 periodi tranquilli.
- **Tabella delle frequenze non valida**: il registro dice il motivo e il file viene messo da parte (`frequencies.json.non-valido`), cosi' l'avviso non torna a ogni avvio.
- **Interfaccia piu' leggera**: l'Attivita' di banda non si ridisegna piu' quattro volte al secondo quando ci sono stazioni in coda; la pagina PSK · RTTY · CW non si ridisegna piu' intera a ogni carattere ricevuto (la finestra di ricezione ridisegna solo l'ultima riga); la pagina del telefono non si ridisegna piu' intera quattro volte al secondo per l'orologio del periodo; la memoria dei nominativi gia' cercati non cresce piu' senza limite; un errore nella barra in fondo, nella barra dei desiderati o nel rotore non svuota piu' tutta la finestra. Misure in `docs/prestazioni-interfaccia.md`.
- **Meno CPU e piu' stabilita' del motore** (misure in `docs/prestazioni-motore.md`, risultati identici): il ricampionamento dell'audio della scheda per il decoder costa 20 volte meno a 48 e 96 kHz (da circa il 2% al 0,1% di un core a 48 kHz, sempre acceso), quello di SSTV e modi testuali un terzo in meno, FT4 e FT8 qualche per cento in meno per periodo. Un `digi.json` con valori impossibili (velocita' RTTY 0) o un solo campione audio non valido (NaN, per esempio da TCI) non fermano piu' per sempre la ricezione di PSK, RTTY e CW; un errore interno del decoder fa saltare solo quel periodo invece di fermare decodifica e trasmissione fino al riavvio.
- **Spazio su disco**: nuova voce «Tieni i file salvati (giorni)» nella pagina Audio (di base 7, 0 = per sempre). All'avvio e una volta al giorno Aurora toglie i file audio dei periodi (`aammgg_hhmmss.wav` nella cartella dei salvataggi) piu' vecchi del limite; `ALL.TXT` oltre 50 MB, o cominciato prima del limite, si rinomina in `ALL-<data>.TXT` e i vecchi oltre il limite si tolgono. Nessun altro file si tocca; il registro dice quanti file e quanto spazio sono stati liberati.
- **CAT che riparte da solo**: se il collegamento con la radio (Hamlib, TCI, FT-991(A) Link, Cat4OM) si ferma per un errore interno, Aurora stacca la radio, scrive un avviso nel registro e ricollega dopo una pausa crescente (fino a 5 tentativi in 10 minuti); nel frattempo la pagina Radio dice «Collegamento perso: nuovo tentativo». Prima la radio restava muta fino al riavvio.
- **Registro piu' chiaro quando si perdono eventi**: se una parte del programma resta indietro e perde eventi interni lo scrive nel registro (al massimo una riga al minuto); per il log dei QSO, l'invio ADIF e il log del contest la riga e' un errore, perche' potrebbe mancare un QSO.
- **Memoria con il motore fermo**: la coda dell'audio verso il decoder tiene al massimo 30 secondi; se il decoder resta bloccato si buttano i blocchi piu' vecchi con un avviso, invece di far crescere la memoria.
- **Cascata**: le misure della finestra si leggono solo quando cambia la sua grandezza, non piu' a ogni riga (meno lavoro per il browser, aspetto identico).
- **CW piu' leggero, stessa decodifica**: la decodifica CW di tutta la banda costa circa il 37% in meno (con 30 stazioni da circa un quarto a circa un sesto di un core) e il ricevitore della pagina CW la meta'; testo, nominativi e velocita' restano identici carattere per carattere (misure in `docs/prestazioni-motore.md`).

## 0.11.243 - 2026-11-12
- **PSK, RTTY e CW, interfaccia**: la finestra «Impostazioni RTTY» si apre solo dalla scritta RTTY nella barra in basso; velocita' e frequenze senza cifre dopo la virgola; «Impostazioni del modo» in ordine; misure del segnale e selettore della frequenza a larghezza fissa; maniglia ben visibile fra le finestre e la colonna di destra.
- **DX Cluster e menu**: sulla cella Commenti compare solo il commento (non piu' il suggerimento lungo della riga); menu del modo e della frequenza con il fondo pieno.
- **CAT, indirizzo CI-V**: avviso quando il numero sembra scritto in esadecimale (88 al posto di 136), con il pulsante per correggerlo.
- **«Accendi» sulle Yaesu e Kenwood**: il comando di accensione parte ora a due coppie pulite (0 e 1,2 s, poi 3,7 e 5,2 s); l'invio a 0,3 s di prima poteva far ripartire la finestra della radio e lasciarla spenta.
- **Cambi di frequenza ravvicinati**: due cambi uno dopo l'altro (due modi scelti di seguito) non si contendono piu' la radio e il primo non finisce con «la radio non ha raggiunto la frequenza».
- **Modi testuali**: una trasmissione fermata con STOP o Esc risulta «interrotta», non «errore».
- **CAT con «Accendi»**: dopo un riavvio (per esempio un aggiornamento) la radio appena spenta ci mette fino a un minuto a tornare pronta; Aurora aspettava solo 15 secondi, chiudeva Hamlib a meta' accensione e ricominciava, anche per tre minuti senza frequenza. Ora aspetta fino a 75 secondi.
- **Linux, uscita audio della trasmissione** (segnalazione di un utente con IC-7100 e scheda USB): con PulseAudio o PipeWire l'uscita si apriva senza chiedere la grandezza del buffer e il server teneva in coda circa due secondi di audio: l'onda partiva in ritardo e il PTT si chiudeva prima che fosse uscita tutta. Ora si chiede un buffer di 40 ms (su Windows resta quello del sistema). Ingresso e uscita si aprono con il formato con cui la scheda lavora (uno o due canali) e non con il massimo dichiarato; se non si apre si provano stereo a 48 kHz, stereo a 44,1 kHz e mono prima di arrendersi. Nell'elenco i canali sono quelli veri («stereo», non «31 canali») e le sorgenti «Monitor of …» stanno in fondo.
- **Registro, scheda audio**: ogni cambio di ingresso, uscita o canale e ogni apertura, riuscita o fallita, scrive una riga nel registro con il nome del dispositivo, la frequenza, i canali, il buffer e l'errore (prima un cambio dalla pagina Audio non lasciava traccia). L'ultimo errore di apertura resta leggibile nella pagina Audio («L'ingresso non si è aperto: …», «L'uscita non si è aperta: …») e in `GET /audio/devices` (`input_error`, `output_error`).
- **Linux e macOS, testi senza «Windows»**: dove Aurora non gira su Windows i testi sul volume non lo nominano piu': «Volume di Windows non disponibile per questo dispositivo» diventa «Il volume di questo dispositivo si regola dal mixer audio del sistema», «Volume di trasmissione (Windows, Pwr)» diventa «Livello di trasmissione (Pwr)», e cosi' i suggerimenti dell'indicatore Rx, della diagnosi e della pagina Audio. Il testo si sceglie dal sistema su cui gira il motore (`/health`, campo `os`), anche dal telefono. Sei lingue piu' l'olandese.
- **Impostazioni › Radio (CAT e PTT) su schermi piccoli** (1024×768): le caselle del collegamento stavano su tre colonne fisse piu' strette del loro contenuto e «Porta» usciva dalla sua cella coprendo «Velocità», con la tendina «Radio» tagliata. Ora il numero di colonne segue la larghezza del riquadro (tre, poi due, poi una) e ogni casella resta dentro la sua cella; nella pagina Audio il cursore del volume va a capo sotto il suo nome.
- **CW, radio che pompa e scrosci di rumore**: davanti al filtro del ricevitore CW c'e' un AGC comandato dal fondo del rumore (due inseguitori, misura sulle righe libere dello spettro audio). Resta spento finche' il rumore sta fermo e in una banda piena di stazioni; quando una stazione forte fa pompare l'AGC della radio, o arrivano scrosci larghi (QRN), rimette a posto il livello prima del filtro. Dentro uno scroscio il decodificatore tiene aperte le due letture (segnale sceso con il rumore o no), non impara da toni e pause disturbati e tiene il doppio delle ipotesi. Nella prova di confronto gli errori medi scendono dal 26,5% al 23,4%: con la radio che pompa dal 26,7% al 22,5% (con segnale forte dal 12% all'1%), con il QRN largo dal 51,9% al 29,8%, e la velocita' non si perde piu'. Nessuna riga peggiora di piu' di 0,1 punti. Serve un audio largo (banda passante da SSB): con il filtro CW stretto della radio l'AGC resta spento.
- **Split da RTTY a FT8**: la radio non va piu' in split da sola. Dopo una caduta breve del CAT (la frequenza che sparisce e ritorna) Aurora riaccendeva lo split vero sul VFO B con l'ultima frequenza di FT8 anche se un cambio di frequenza l'aveva gia' spento, e rimetteva lo Split DX di uno spot «UP N» lasciato mentre la radio non rispondeva; ora lo split di FT8 («Split: Radio») si accende solo prima di una trasmissione FT8, con OmniRig, TCI e Cat4OM il cambio di frequenza lascia la radio in simplex come con Hamlib, e tornando a FT8 dalla pagina PSK · RTTY · CW lo Split DX si spegne sempre. In PSK, RTTY, CW e SSTV si trasmette in simplex (o con lo Split DX scelto): prima, con lo split di FT8 acceso, la trasmissione usciva spostata e la radio restava in split.
- **«Rimanda i QSO persi» anche per il server UDP secondario**: nella pagina Programmi collegati, gruppo «Invia file ADIF del QSO per il log», la casella «Rimanda i QSO persi quando il log si riapre» (accesa di base): con Log4OM chiuso il QSO resta in coda e parte quando si riapre, senza creare un destinatario nelle Integrazioni.

## 0.11.242 - 2026-11-12
- **Windows 10 prima della versione 2004**: Aurora non partiva («Impossibile trovare il punto di ingresso WerRegisterAppLocalDump»); la funzione ora si cerca solo se c'e'.
- **PSK, RTTY e CW**: il testo trasmesso resta nella finestra di trasmissione (storico sopra la casella) e non compare piu' nella ricezione (voce nel menu Vista per riaverlo); il doppio Esc ferma la trasmissione e spegne il CQ automatico; il tasto RX/TX della barra in basso premuto in trasmissione la ferma; maniglie piu' discrete e maniglia visibile fra le finestre e il log.
- **SSTV**: «Trasmetti» in cima prima della scelta del modo, con il tasto F1; Esc ferma la trasmissione; tolta la barra doppia sotto l'immagine e l'etichetta «In ascolto».
- **DX Cluster**: passando sulla cella Commenti compare sempre il commento intero.
- **Avvisi della stazione**: nessun avviso nei primi 20 secondi dopo l'avvio; «nessun messaggio da N minuti» si conta da quando si torna sulla pagina (non compare piu' dopo un periodo passato in CW, PSK o SSTV).
- **Pannello «Segnali» di tutta la banda** (segnalazione di un utente): la tendina «Convalida» ora si cambia davvero (la pagina perdeva le impostazioni di tutta la banda rileggendole dal core: la scelta tornava subito «Normale» e il salvataggio successivo la riportava al valore di base, insieme a spot locali e «solo CQ»); la scelta e' un menu a comparsa che non si chiude mentre l'elenco si aggiorna. Pulsante «Pulisci» (elenco, storico e nominativi sulla cascata; nel core i canali ripartono da zero, rotta `POST /digi/band/clear`). I nominativi sulla cascata spariscono dopo 75 s senza sentirli e si spengono tutti da Vista > «Nominativi sulla cascata». Il pannello si ridimensiona trascinando la lineetta sul bordo alto (da tre righe a meta' colonna, altezza ricordata).
- **SSTV, cronologie in strisce orizzontali**: «Ricevute» e «Trasmesse» passano dalla colonna a destra a due strisce larghe quanto la pagina sotto la finestra, miniature basse su una riga (la ricezione resta tutta in vista su 1366x768); freccette ◀ ▶ a lato di ogni striscia (si spengono agli estremi), rotella e frecce della tastiera; nell'immagine aperta in grande le frecce precedente/successiva (anche ← →) scorrono la stessa cronologia. Su finestre strette e telefono resta in fondo alla pagina.
- **Log, correggere o cancellare un QSO** (segnalazione #47): nella pagina Log un doppio clic sulla riga o «Modifica» apre la finestra con nominativo, data e ora, banda, frequenza, modo, rapporti, locatore, nome, QTH e commento, con «Salva», «Annulla» ed «Elimina» (con conferma); lo stesso con un doppio clic nel pannello Log della Stazione. La correzione cambia il log di Aurora e il suo file ADIF (riscritto tutto insieme, soli campi corretti) e i «gia' lavorati» si ricalcolano; ai log esterni (UDP, Wavelog, ClubLog, QRZ, LoTW) non si rimanda nulla. Il log di Log4OM2 resta in sola lettura e il pannello lo dice. Nuove rotte `GET`, `PATCH` e `DELETE /api/v1/log/qsos/{id}`; il log conserva anche il commento del QSO.
- **CW, stazione nuova a tutt'altra velocita'**: all'avvio e dopo un silenzio lungo la velocita' misurata dal ricevitore a soglia e' un'ipotesi in piu' per il decodificatore (non una guida); nella prova dell'avvio a freddo gli errori dei 30 secondi dopo il cambio di stazione scendono dal 6,2% al 5,8%.

## 0.11.241 - 2026-11-12
- **Installatore, schermata quando non riesce**: invece della pagina tecnica «Installazione interrotta» compare, nella lingua dell'installatore, il motivo in parole semplici (WebView2 non installato, file bloccati da un altro programma, poco spazio, programma tolto dall'antivirus, versione piu' nuova gia' installata) con cosa fare e se il rapporto anonimo e' partito; poi Riprova, Apri il registro (con la pagina delle segnalazioni) o Chiudi. Il programma tolto dall'antivirus subito dopo la copia ora conta come installazione non riuscita.
- **Dimensione del testo sopra il 100%** (segnalazione #49): la pagina resta in uno schermo; prima l'altezza dello schermo veniva ingrandita insieme al testo e la cascata in fondo e le colonne restavano tagliate.
- **Aggiornamento che si fermava** (rapporti del 2026-11-12, due PC fermi sulla 0.11.238 e 0.11.239): il controllo dei programmi che tengono aurora-desktop.exe fermava l'aggiornamento silenzioso anche con Aurora chiusa, se il file lo teneva un altro programma (antivirus, servizio di Windows). Ora l'installatore scrive nel suo registro chi lo tiene, richiude Aurora e riprova per qualche secondo, poi va avanti lo stesso mettendo da parte il programma vecchio (aurora-desktop.exe.old, che Aurora toglie al primo avvio).
- **Senza WebView2** Aurora lo installa: con «Sì» scarica l'installazione gratuita di Microsoft, la apre e alla fine si riapre da sola; se lo scaricamento non riesce apre la pagina di Microsoft.
- **CAT, rigctld che chiude subito il collegamento** (cinque PC): il messaggio dice che la radio non risponde a Hamlib (accensione, porta COM, velocita', modello) con le ultime righe di rigctld, invece di «connessione interrotta forzatamente dall'host remoto».
- **Rapporti**: su Linux le disconnessioni della libreria PulseAudio («Client disconnected», 63 righe da un PC con l'audio che funzionava) non si segnalano piu' come errori.
- **Riquadro del nominativo** a contrasto: nero con testo bianco nei temi scuri, bianco con testo nero nel tema chiaro (etichette verdi come prima).
- **DX Cluster, commento intero**: passando con il mouse su un commento tagliato compare tutto nel riquadro.
- **Log chiuso, i QSO arrivano dopo** (Impostazioni › Log, cluster e servizi › Programmi collegati › Integrazioni, casella «Rimanda i QSO persi» per ogni destinatario con ADIF su UDP o XML N1MM): per un log su questo PC Aurora guarda nella tabella delle porte UDP del sistema se il programma e' in ascolto; se e' chiuso il QSO resta in coda (file `log-in-attesa.json`, anche dopo un riavvio) e parte da solo quando il log si riapre, dopo tre controlli di fila (circa 15 s), nell'ordine dei QSO. Ogni QSO parte una volta sola; dopo sette giorni in coda si scarta. Con un indirizzo di un altro PC i QSO partono subito come prima. Nuova voce della Guida «Log chiuso: i QSO arrivano dopo».
- **SSTV, FSK ID come MMSSTV**: dopo ogni immagine si trasmette il nominativo della stazione in FSK (2100/1900 Hz, caratteri da 6 bit, inizio, fine e somma di controllo come MMSSTV, che lo legge); si spegne in Impostazioni › SSTV › Trasmissione. In ricezione il nominativo si legge dopo l'immagine, compare sopra l'immagine e nella scheda del modo, va nella cronologia e nel campo Nominativo del log SSTV.
- **SSTV, modo riconosciuto anche senza VIS**: con il VIS perso (ascolto acceso a immagine cominciata, disturbo) il modo si riconosce dal ritmo delle righe di sincronismo, come il modo automatico di MMSSTV, con la stima dello scarto di sintonia. Una volta agganciato il modo resta fino alla fine dell'immagine: un VIS falso in mezzo a un disturbo non lo cambia piu', mentre una trasmissione nuova dopo un'immagine interrotta parte dal suo VIS. Una ricezione senza sincronismo si chiude dopo 6 secondi anche nei modi lenti.
- **SSTV, riferimenti di sintonia** sullo spettro sotto l'immagine: sincronismo 1200 Hz, nero 1500, bianco 2300, VIS 1100/1300 e leader 1900; con lo scarto stimato una riga rossa mostra dove arriva davvero il sincronismo.
- **SSTV, pulizia dal rumore nella ricezione**: «Originale / Pulita» con Ordine e Levigatezza anche sotto l'immagine in arrivo o appena ricevuta, non solo nella cronologia.
- **SSTV, ascolto sempre acceso con la pagina aperta**: l'accensione mandata una volta sola all'apertura poteva perdersi (finestra aperta gia' sulla pagina SSTV mentre il motore partiva, o un'altra vista che lasciando la pagina spegneva l'ascolto) e allora l'ascolto ripartiva solo alla visita dopo. Ora resta acceso finche' non si preme «Ferma ascolto», anche mentre si compone un'immagine; durante la propria trasmissione si sospende e poi riprende da solo.
- **SSTV, log con la ricerca del nominativo**: scritto o arrivato dall'FSK ID, il nominativo si cerca subito con la ricerca gia' impostata (QRZ.com o HamQTH) e riempie nome, QTH e il nuovo campo Locatore lasciati vuoti; il paese viene da cty.dat. La ricerca del nominativo riporta ora anche il locatore.
- **SSTV, pagina piu' compatta**: nel compositore i comandi dei livelli stanno sulla riga del nome, grassetto, corsivo e allineamento sono affiancati e la tavolozza dei colori e' piccola, cosi' con tre o quattro testi tutto resta in vista. Ricevute e trasmesse sono due riquadri identici in una colonna a destra (in fondo alla pagina sulle finestre strette e sul telefono), cosi' ricezione e compositore salgono e non serve scorrere.
- **Menu del tasto destro nelle caselle di testo** (programma Windows): restano solo Annulla, Ripeti, Taglia, Copia, Incolla, Elimina e Seleziona tutto, quelli di WebView2; spariscono Emoji, Incolla come testo normale, Direzione di scrittura, Lettura vocale, Altri strumenti e le altre voci che a una stazione radio non servono. Vale per la finestra principale e per quelle a parte.
- **«Cancella tutto» nel menu del tasto destro** (programma Windows): nelle caselle di testo, in fondo al menu, una voce svuota la casella su cui si è cliccato; serve soprattutto alla finestra di trasmissione di PSK·RTTY·CW, che si svuota insieme al testo da trasmettere (una trasmissione già partita continua). Il testo della voce segue la lingua dell'interfaccia, olandese compreso.
- **CW, decodificatore probabilistico**: il testo lo decide un traliccio che tiene aperte le letture piu' probabili (velocita' da 5 a 60 WPM, modo di manipolare che si adatta, parole del traffico CW) e sceglie con due caratteri di ritardo, con la probabilita' di ogni carattere; davanti c'e' un noise blanker contro le scariche. Nella prova di confronto gli errori medi scendono dal 45,7% al 24,2% (fldigi 73,6%): con il rumore bianco a -10 dB in 3 kHz dal 68,3% all'8,3%, a -12 dB dal 92,6% al 26,2%; con le scariche dal 63,8% al 21,2%. La decodifica SOM resta per il tasto a mano.
- **CW, banda del filtro al volo** dal menu Modo e dalla tendina nella barra in basso, anche larga (1000 Hz) per una panoramica.
- **CW, tutti i segnali della banda nella pagina**: sopra la cascata il pannello «Segnali» decodifica ogni segnale CW della banda audio con il suo ricevitore, una riga per segnale (frequenza, WPM, S/N, nominativo con bandiera e ruolo CQ o DE, ultimo testo con i caratteri incerti in grigio); clic per sintonizzare, doppio clic per i 60 s di storico; i nominativi compaiono anche sulla cascata sopra la traccia. Thread a parte con limite di CPU (un quarto di un core: con troppi segnali restano i piu' forti), acceso di base e spegnibile dal menu Opzioni; nominativi verificati come spot locali nel pannello del DX Cluster di Aurora (mai in rete). Nuova rotta `GET /api/v1/digi/band` ed evento `band` (al massimo due al secondo).
- **PSK, tutti i segnali (browser)**: in PSK31 e PSK63 il pannello «Segnali» legge insieme ogni segnale del modo scelto, ognuno con il suo ricevitore: il rivelatore cerca l'energia larga quanto un PSK (le portanti pure si scartano) e apre un canale in prova, che entra nell'elenco quando lo squelch sulla qualita' della fase si apre (altrimenti si chiude e la frequenza non si riprova per un minuto). Frequenza, S/N in 3 kHz, nominativo con bandiera, ultimo testo con gli incerti in grigio, righe evidenziate e conteggio di chi chiama CQ; nominativi verificati come spot locali. 30 stazioni PSK31 a -8 dB: 30 nominativi verificati su 30, 0,9% di un core. Si spegne dal menu Opzioni («Tutti i segnali della banda (PSK)»).
- **PSK, scariche (QRN)**: il ricevitore PSK31 e PSK63 ha davanti un noise blanker senza ritardo; senza scariche non cambia niente, con le scariche gli errori della prova di confronto scendono dal 27,7% al 12,6% in PSK31 (fldigi 30,5%) e dal 41,6% al 30,3% in PSK63 (fldigi 48,2%).
- **Tutta la banda, convalida dei nominativi a livelli**: Aurora conta le forme dei nominativi di ogni paese (prefisso, cifre, lettere del suffisso) dal log, dagli spot del DX Cluster e da MASTER.SCP nella cartella dei dati, e le usa come probabilita' a priori: forma tipica (almeno l'1% del paese), insolita (0,05-1%), sospetta (meno). Livelli Minima, Normale, Severa e Massima nella tendina «Convalida» del pannello «Segnali» (e nelle Impostazioni); una forma rara deve ricorrere di piu' per essere verificata; le serie non assegnate dall'ITU si scartano.
- **Tutta la banda, regole degli spot locali**: S/N riferito a 500 Hz misurato a tasto abbassato (mediana degli ultimi 15 s, il QSB non lo sposta), WPM e CQ o DE nel commento, solo nominativi verificati, al piu' uno spot per nominativo e banda ogni 10 minuti (di nuovo con uno spostamento oltre 1 kHz o quando la stazione passa a chiamare CQ); opzione «Spot locali solo di chi chiama CQ».
- **PSK, varicode letta con le probabilita'**: ogni bit ha il suo rapporto di verosimiglianza e un fascio di ipotesi legge solo codici varicode validi; i caratteri incerti non si stampano (squelch sulla probabilita'). Errori medi nella prova di confronto: PSK31 dal 17,2% al 14,0% (fldigi 20,5%), PSK63 dal 35,2% al 29,6% (fldigi 37,8%); sul solo rumore, squelch spento, 35 caratteri al minuto invece di 262.
- **PSK, RTTY e CW, finestra di ricezione**: il tasto destro apre un menu nostro (sulle parole Nominativo, Nome, QTH, Locatore, Rapporto ricevuto per il QSO in corso; sempre Copia e Cancella tutto); il doppio clic su un nominativo lo mette nel QSO in corso e cerca nome, QTH, locatore e paese con la ricerca configurata (QRZ.com o HamQTH).
- **RTTY, ricevitore oltre** (`docs/progetto-rtty-oltre.md`, passi 8-16): ogni carattere ha la probabilita' di essere giusto e quelli incerti compaiono in chiaro; squelch statistico sulla probabilita' degli ultimi caratteri (zero caratteri inventati sul rumore, apre fino a 1,6 dB piu' in basso di quello su S/N); soppressore d'impulsi; tre catene in parallelo (normale, con limitatore, con livelli riferiti al rumore) fuse carattere per carattere (AGC che pompa da illeggibile a −2,8 dB, flutter e alte latitudini −4,3 e −1,7 punti di errori, CCIR medio −1,6 dB, portante vicina −0,7 dB); cambio lettere/cifre perso corretto a fine parola con un modello del testo radioamatoriale; parole ripetute sommate sui valori morbidi. Sintonia fine a decisione guidata, RTTY multicanale e diversity a due ingressi pronti nel motore (non ancora nell'interfaccia). Sul rumore bianco Aurora resta pari o meglio di fldigi e MMTTY; con fading veloce, portante nella banda e AGC MMTTY resta avanti.
- **RTTY, finestra «Impostazioni RTTY»** (clic sul modo nella barra in basso o RTTY nel menu Modo): Rev, AFC, Snap, Squelch, UOS, soglia, frequenze, ricevitore, Shift, Baud e set di caratteri (anche minuscole, cirillico MTK-2 e scandinavo) in quattro profili Set 1-4; velocita' da 10 baud.
- **PSK, RTTY e CW, trasmissione aperta**: RX/TX e Pausa aprono la trasmissione e la tengono accesa, il testo scritto parte mentre si scrive e la parte non ancora partita si corregge anche a meta' (anche durante una macro); i caratteri partiti via radio si colorano al ritmo vero dell'audio e l'eco nella ricezione arriva carattere per carattere. Catena di trasmissione a flusso nel motore (ricampionamento senza salti, campioni contati sull'uscita della scheda).
- **CW, rumore misurato istante per istante**: accanto al filtro del tono due filtri sui lati (larghi circa due volte la velocita' di simbolo, uno solo se dall'altra parte c'e' una stazione) e un minimo scorrevole di 3 s dicono al decodificatore probabilistico quanto rumore c'e' in ogni momento: ogni tono si giudica con il rumore di quell'istante. I campioni tolti dal noise blanker arrivano come «cancellati» (ne' tono ne' pausa). Nella prova di confronto, con due righe nuove: AGC della radio che pompa per una stazione forte nella banda dal 39,4% al 26,7% di errori, QSB dal 54,1% al 52,1%, tono spostato di 25 Hz dal 24,7% al 20,5%; media di tutte le righe dal 28,1% al 26,5% (tasto a mano dal 23,6% al 25,3%).
- **CW, aggancio rapido del ricevitore a soglia** (quello della 0.11.240, della decodifica SOM e del ricevitore probabilistico spento), che all'avvio e dopo un cambio di modo sbagliava per un po': le prime coppie punto-linea pesano di piu', valgono anche i toni di caratteri chiusi troppo presto e per due secondi l'AGC corre il doppio; dopo 2,5 s di silenzio (stazione nuova) si aggancia di nuovo. Nella nuova prova «avvio a freddo» a 0 dB in 3 kHz gli errori nei primi 15 s scendono dal 7,1% al 4,1%, dopo un cambio di stazione da 30 a 16 WPM dal 78,8% al 3,6%. Il decodificatore probabilistico (di base) non sbaglia nei primi 15 s, prima e dopo.
- **CW, «TX alla velocita' ricevuta»** nel menu Modo e tasto «TX = RX» nella barra in basso: la velocita' di trasmissione diventa quella misurata sulla stazione ricevuta. La velocita' mostrata si misura ora su tono + pausa, entro il 5% (prima a gradini del 9%).
- **Cascata, anti-click** (menu Vista della pagina PSK · RTTY · CW, acceso di base): le righe orizzontali dei click di manipolazione delle stazioni CW manipolate dure spariscono, i segnali restano (energia in piu' lontano dal tono da 17,4 a 1,4 dB, tono -0,6 dB). Vale mentre la pagina ascolta, anche per la cascata delle altre pagine.
- **Barra di stato**: tasto destro su qualunque casella per Squelch, AFC, Lock, Snap, soglia dello squelch, orologio UTC e TX lampeggiante.

## 0.11.240 - 2026-11-12
- **RTTY, ricevitore rifatto**: la frequenza e' il centro fra i due toni e in USB il mark e' il tono alto (prima mark e space erano invertiti e il clic al centro di un segnale non ascoltava nessuno dei due toni); tasto «Rev» e inversione automatica con la radio in LSB; filtro sagomato, compensazione del fading, controllo dell'inizio del carattere, orologio di bit che si corregge sui fronti, ricevitore a discriminatore per gli spostamenti stretti, ritorno alle lettere dopo uno spazio (UOS), squelch sul rapporto segnale/rumore; poi front-end decimato (6,6 volte piu' veloce), valori morbidi e decodifica del carattere intero. Shift, velocita' Baudot e Rev si scelgono anche dalla barra in basso e dal menu Modo; lo spostamento di 23 Hz ora e' accettato.
- **Cat4OM completo**: «Cerca» nella pagina Radio mostra i gruppi e le radio di Cat4OM con il loro stato e «Usa» li sceglie; audio in rete in ricezione e trasmissione con il dispositivo «Cat4OM (audio in rete)» nella scheda Audio, stream aperto prima del PTT ed errori chiari.
- **Contest diviso per modo** nelle Impostazioni: Modi › FT8 · FT4 › Contest · Fox/Hound e Modi › VHF · EME › Contest (solo i contest con MSK144 o Q65).
- **WebView2 mancante**: Aurora mostra un messaggio con il link all'installazione di Microsoft e si chiude, invece di cadere e ripartire di continuo.
- **Correzioni dai rapporti**: tolleranza del 2% sulla durata delle trasmissioni lunghe (Tune, WSPR) con i numeri nel messaggio d'errore; dopo un aggiornamento non riuscito si riapre l'installatore; rigctld che si chiude appena collegato viene detto con le sue ultime righe; la pulizia dei rapporti non toglie piu' parole comuni come «User» o «Radio»; i messaggi del motore indicano i percorsi nuovi delle Impostazioni.
- **Macro**: resta solo «Ripristina le macro di Aurora»; tolta l'importazione da file di un formato esterno.
- **Installatore, registro e rapporti**: ogni installazione o aggiornamento scrive `installazione.log` nella cartella dei dati (versioni, modo, Windows, spazio libero, WebView2, Aurora chiusa, file bloccati o non copiati, file tolti dall'antivirus, esito). Se l'installazione non riesce l'installatore manda un rapporto anonimo e il registro ripulito (area «installatore», solo con i rapporti accesi); se riesce con degli avvisi lo manda Aurora al primo avvio, una volta sola. Il registro ripulito entra anche nei pacchetti del crash e dell'assistenza. PowerShell lanciata dall'installatore non resta piu' appesa ad aspettare l'ingresso (`-InputFormat None`).
- **PSK31 e PSK63, ricevitore rifatto** sul modello di fldigi 4.2.13: filtro a coseno rialzato e filtro adattato «pskcore» al posto della sola somma mobile, sincronismo ad anticipo/ritardo, DCD sul preambolo e sulla coda, squelch sulla qualita' della fase (0-100, non piu' sul volume) con la tenuta di 20 simboli, AFC che si muove solo con un segnale PSK (prima vagava sul rumore fino a 30 Hz), S/N e IMD nella barra di stato. Si ricevono anche è é ì ò ù e gli altri caratteri da 12 bit, che prima si perdevano. In trasmissione il segnale sale dal silenzio senza «click» e chiude con 32 simboli di portante (64 in PSK63) che spengono il DCD di chi riceve. Nella prova di confronto con fldigi come arbitro gli errori medi scendono dal 56,8% al 17,2% in PSK31 (fldigi 20,5%) e dal 66,2% al 35,2% in PSK63 (fldigi 37,8%).
- **CW, ricevitore rifatto** prendendo da fldigi: filtro con banda 50, 100, 150, 250 o 500 Hz (150 di base, nel menu Modo), media dopo il rivelatore legata alla velocita' ricevuta, livelli del segnale e del rumore che reggono QSB e scariche, velocita' stimata solo dalle coppie punto-linea sicure, spazio fra le parole a 4,5 unita', segni di procedura <AR> <BT> <KN> <SK> in ricezione, in trasmissione e nelle macro, decodifica SOM di fldigi facoltativa per il tasto a mano. Lo squelch guarda il rapporto segnale/rumore misurato sullo spettro, non il volume, e sotto i -16 dB non si stampa niente nemmeno con lo squelch spento: sul solo rumore niente caratteri inventati. Un segnale forte altrove nella banda non zittisce piu' il CW. Nella prova di confronto gli errori medi scendono dal 128% al 45,7% (fldigi 73,6%); a -4 dB in 3 kHz Aurora sbaglia l'1,6% dei caratteri, fldigi il 78%.
- **CW, AFC** (issue #46): prima l'interruttore non faceva niente. Ora il tono si aggancia a una stazione spostata di qualche decina di Hz (fino a ±100 Hz) e segue la deriva lenta, senza muoversi sul solo rumore.
- **Squelch di PSK e CW su scala relativa**: la soglia vecchia in dB assoluti, che cambiava con il volume, si ignora e valgono le soglie nuove (qualita' 15 in PSK, S/N -15 dB in CW).
- **Impostazioni, pagine nuove**: PSK · RTTY · CW › «Scansione e memorie» (sosta su ogni stazione, fermarsi alla prima, ora e frequenza nel testo; le 20 memorie del menu Opzioni si vedono, si richiamano e si svuotano; «Proprieta' della scansione…» del menu apre questa pagina) e il Contest diviso per modo: Modi › FT8 · FT4 › Contest · Fox/Hound e Modi › VHF · EME › Contest (solo i contest con MSK144 o Q65), con le impostazioni vere del contest scelto (attivita', scambio, categoria, dati del Cabrillo), le stesse della finestrella della pagina Contest. L'ingranaggio della pagina Contest apre il ramo del modo in uso.
- **Impostazioni senza voci doppie**: la registrazione dei QSO (chiedere, registrare da solo, svuotare DX Call e Grid, ALL.TXT) sta solo in Modi › Comune a tutti i modi › Registrazione e comportamento; il tempo di sorveglianza Tx solo nella Sequenza, con le altre opzioni di trasmissione.
- **Griglie e paesi non confermati distinguibili** (issue #40): con «lavorato ma non confermato = nuovo» acceso, in Attivita' di banda la riga nuova solo per la mancata conferma ha lo stesso colore della novita', piu' chiaro e a righe (come lo sfondo sfumato di GridTracker); la novita' vera resta piena. Il motore lo dice con `unconfirmed` nel messaggio decodificato; anteprima in Aspetto e avvisi › Colori.
- **Avviso sulla frequenza Tx**: se il segnale trasmesso esce da 200-2700 Hz (molte radio li' tagliano la potenza e sembra che Aurora trasmetta al minimo) il campo Tx dei Comandi diventa rosso e all'inizio della trasmissione compare un avviso rosso. Non blocca la trasmissione, come WSJT-X.
- **Impostazioni riorganizzate ad albero**: cinque famiglie colorate (Stazione, Modi, Log cluster e servizi, Aspetto e avvisi, Accesso e assistenza) con sottofamiglie e pagine che si aprono a fisarmonica; i Modi hanno un ramo ciascuno (FT8 · FT4, JT65 · JT9 · FST4, VHF · EME, WSPR · FST4W, PSK · RTTY · CW, SSTV, Satelliti, Contest · Fox/Hound) con le impostazioni prese da Filtri, Generale, Servizi online e dalle finestre delle pagine. All'apertura tutto chiuso e la pagina Informazioni, con le ultime novita' e «Sostieni Aurora»; l'ingranaggio di ogni pagina apre il ramo del suo modo. Nuova pagina Dati personali (nome, cognome, QTH, email facoltativa) condivisa con PSK·RTTY·CW. I collegamenti vecchi alle schede portano alla pagina nuova; finestra un po' piu' larga.

## 0.11.239 - 2026-11-12
- **Tune** parte subito anche a meta' di un periodo lungo (FST4, FST4W, WSPR), come WSJT-X; prima aspettava l'inizio del periodo dopo. Resta al massimo 2 minuti e il cambio di periodo non lo taglia.
- **JT65, Clear Avg**: pulsante ⟲ accanto ad AP e Prof. per azzerare la media su piu' periodi (prima l'azzeramento c'era solo nel motore).
- **DX Cluster, testi**: con il clic singolo scelto nelle pagine PSK, RTTY e CW il suggerimento della riga e dello Split DX dice «Clic» e non piu' «Doppio clic»; l'avviso sugli split lontani rimanda allo Split DX in Impostazioni › DX Cluster invece di dire «non ancora fatto».
- **PTT su RTS/DTR, porta occupata**: il messaggio dice quale programma tiene la porta e di riavviare Aurora dopo averlo chiuso (la porta del PTT si apre all'avvio); prima consigliava «Collega», che non serviva.
- **WSPRnet**: la scheda mostra quanti invii aspettano ancora, compreso quello in corso, invece di un esito sovrascritto a ogni richiesta.
- Pulizia del codice: tolta la vecchia pagina Impostazioni non piu' raggiungibile (con i suoi 36 testi); stato del CAT costruito in un punto solo; modo del trasmettitore, data di WSPRnet e menu a comparsa (nominativo e colonne) in un'unica funzione o componente; su Windows la chiusura di un rigctld rimasto aperto aspetta il processo vero (al massimo 2 s) invece di una pausa fissa.
- **Satelliti, mappa del mondo inclusa**: «Mappa di Aurora» con terre e confini (Natural Earth 1:50 milioni) sotto giorno e notte, tracce e impronte; e' la mappa di base se non c'e' «Contour HiRes». Le mappe in immagine aggiunte restano nella tendina (prima senza un'immagine la pagina mostrava solo uno sfondo blu).
- **Linux, audio**: Aurora parla con PulseAudio e PipeWire (pipewire-pulse) come WSJT-X e JS8Call e mostra gli stessi ingressi e uscite (prima solo i dispositivi ALSA, con nomi doppi che aprivano sempre lo stesso, spesso occupato). Il nome del dispositivo di WSJT-X (`alsa_input.usb-…analog-stereo`) vale anche scritto a mano o in `AURORA_AUDIO_DEVICE`. Senza server audio si torna ad ALSA; su Windows non cambia nulla.
- **Linux, CAT**: con le radio non Icom (FT-857D e le altre) l'Hamlib 4.5 di Debian 12 chiudeva rigctld per un'impostazione delle sole Icom (`no_xchg`), ora passata solo alle Icom; PTT su RTS/DTR con il modello Dummy («solo PTT, senza CAT») sulla porta indicata; attesa di rigctld portata a 15 s (una Icom a 4800 baud si apre lentamente) con le righe di rigctld nel messaggio e nel registro; elenco delle porte (`/dev/ttyUSB*`, `/dev/ttyACM*`, su macOS `cu.usbserial*`) con produttore e nome stabile di `/dev/serial/by-id`, accettati anche i percorsi lunghi fino a 255 caratteri.
- **Sicurezza**: il motore locale non si fida piu' di qualunque connessione da questo PC: una pagina di un altro sito aperta nel browser non legge piu' lo stato (nominativo, locatore, log) e non puo' far trasmettere la radio; protetti anche dal DNS rebinding la fiducia locale e l'accesso senza codice. SQLite incorporato aggiornato (rusqlite 0.42, RUSTSEC-2026-0459).
- **Split DX**: se lo spegnimento non riesce la radio non resta piu' in split con Aurora che lo dice spento (TCI, Cat4OM, OmniRig); «Split DX: spegni» rifiutato in trasmissione; dopo una riconnessione di Hamlib lo Split DX si rimette; Cat4OM lo spegne alla chiusura anche dopo un riavvio di Cat4OM. Commenti con «UP 14.0305», «QSX 21.2», intervalli di frequenze e locatori «DN31» letti bene; un solo comando anche con il clic singolo delle pagine PSK/RTTY/CW; se lo split non e' possibile la radio va comunque sullo spot.
- **WSPR, FST4W, FST4 con split Rig o Fake It**: il tono si sposta dello stesso XIT del VFO (prima uscivano fuori frequenza). FST4W ascolta nella sottobanda 1400-1600 Hz come WSJT-X (prima attorno alla barra Rx di FT8). Tune al massimo 2 minuti nei periodi lunghi. Periodo FST4/FST4W giusto nell'interfaccia e selettore delle frequenze in FST4/FST4W.
- **Porta COM occupata e OmniRig**: un rigctld che non parte (antivirus) non e' piu' scambiato per porta occupata; si chiudono solo i rigctld orfani delle cartelle di Aurora e non passano davanti al programma che tiene davvero la porta; su Linux «Permission denied» non e' piu' «porta occupata». OmniRig: i thread bloccati non si accumulano con Scollega/Collega, un cambio di banda vecchio non arriva alla radio minuti dopo, l'avviso «la radio e' in linea?» non e' piu' riscritto.
- **Cat4OM**: la porta Control 127.0.0.1:17301 scritta a mano ora vale (il vecchio valore di base si toglie solo dai file vecchi); Log4OM chiuso non manda piu' rapporti d'errore.
- **Interfaccia**: Tx Pct si manda solo a Invio o uscendo dal campo (svuotarlo mandava 0); riga ferma del QSO visibile sotto i titoli della Finestra RX, messaggio a tutta larghezza; «Metti in coda» giusto anche sulle righe vecchie; rotore che segue il DX vivo e non interroga quando e' nascosto; colonne: Alt+Maiusc+freccia sulla colonna elastica, menu dentro la finestra, «Adatta tutte» che non perde le larghezze; JT65 resta nel gruppo FT8; lingua letta dopo le impostazioni del server e non cambiata alle installazioni esistenti; voce in inglese per l'olandese; avviso «contest» mostrato; collegamenti a Telefono e File nelle Impostazioni.
- Prove: 1976 del Rust e 1089 dell'interfaccia; clippy con le correzioni automatiche di stile.
- **PSK·RTTY·CW**: tolte dal menu le voci per importare le macro da altri programmi (resta «Ripristina le macro di Aurora»); barra di stato con un solo carattere in tutte le caselle (anche frequenza e dati del modo).
- **Rotore**: nella sua pagina e nella finestra a parte e' meno della meta' di prima.
- **Riquadro del nominativo**: LoTW compare solo se la stazione lo usa, in verde e senza data; se non lo usa non compare. Anche dal DX Cluster si guarda l'elenco pubblico dell'ARRL (prima solo QRZ.com, e una stazione su LoTW poteva risultare «✖ LoTW»).

## 0.11.238 - 2026-11-11
- **Griglie spostabili nella Finestra RX e nel Log**: come nel DX Cluster e nel contest, linee ben visibili tra righe e colonne (tema scuro e chiaro) e colonne che si spostano trascinando il titolo e si allargano trascinandone il bordo (doppio clic: larga quanto il contenuto; Alt+frecce da tastiera; tasto destro: «Ripristina colonne»), ricordate su questo dispositivo. La Finestra RX ha ora i titoli UTC (o «Età»), dB, DT (con «Mostra la colonna DT» acceso), Messaggio e Paese; clic, doppio clic per rispondere, righe Tx con «×N», LoTW e tasto destro restano come prima. Anche il log della Stazione (Data, Nominativo, Banda, Modo, Rapporti, Paese) e il log di PSK·RTTY·CW, che si allargava gia', ora si riordinano.
- **PSK·RTTY·CW, barra di stato**: tolte data e ora (l'ora c'e' gia' in alto); caselle tutte della stessa altezza e dello stesso carattere, testo centrato, frequenza allineata con «Hz».
- Testi, Guida e Novita': tolti i confronti con altri programmi in tutte le lingue.
- **DXpedition**: nella riga dell'elenco, nello spazio libero accanto al paese, la via QSL accorciata («LoTW», «OQRS», «via M0OXO»); intera passandoci sopra.
- **DX Cluster, colonna Modo anche per CW, SSB e gli altri modi**: se il commento non dice il modo, Aurora lo prende dalle frequenze di lavoro di FT8, FT4, JS8, WSPR e PSK31 e poi dal band plan IARU Regione 1 (CW nei tratti solo CW, SSB in quelli della fonia, FM sopra 29,52 MHz); nei tratti misti resta vuoto. Il commento riconosce anche VARA, JS8, Q65, FST4, Olivia, MFSK, FreeDV. Filtro Modo con FM, JS8, VARA, SSTV, JT65, Q65, MSK144, WSPR. Guida in sei lingue.
- **Cat4OM con la scoperta automatica**: come Decodium, Aurora chiede alla porta di gestione di Cat4OM (127.0.0.1:17300) il gruppo e la sua porta Control (per esempio 5001) e avvia il gruppo se e' fermo; i campi Gruppo e Control vuoti mostrano in grigio quelli trovati. Messaggi chiari se la porta di gestione non risponde o chiede la password.
- **Split DX** dal DX Cluster: doppio clic su uno spot con «UP 5», «5UP», «10up», «DN 2» o «QSX 14.030» nei commenti mette la radio in ricezione sullo spot (VFO A) e in trasmissione sul VFO B spostato, con lo split acceso (Hamlib, OmniRig, TCI, Cat4OM); etichetta «UP 5» nella riga, indicatore con «Split DX: spegni», interruttore in Impostazioni › DX Cluster (acceso di fabbrica), Guida in sei lingue.
- **PC lento**: l'avviso propone di abbassare la profondita' di decodifica di un gradino, con il pulsante «Passa a Normale» (o «Passa a Veloce» se gia' a Normale) e il collegamento all'impostazione; Aurora non la cambia mai da sola e, chiuso, l'avviso non torna per quella profondita' fino al riavvio.
- **Rapporti degli errori**: la «decodifica lenta» parte al massimo una volta per installazione e versione (prima a ogni avvio da ogni PC vecchio); la riga resta nel log locale.
- **Porta della radio occupata**: se la porta seriale non si apre perche' la tiene un altro programma («Accesso negato»), «Accendi», Hamlib e il PTT su RTS/DTR dicono quale (OmniRig, WSJT-X, JTDX, MSHV, Log4OM, Cat4OM, HRD, N1MM, JS8Call, fldigi, flrig...) e cosa fare, con un avviso a schermo e non piu' come errore da segnalare; un rigctld rimasto orfano da un Aurora chiuso male si chiude da solo e si riprova. L'elenco dei processi si legge con le API di Windows, senza PowerShell.
- **OmniRig piu' paziente e sicuro**: alla prima creazione (OmniRig che si avvia) 30 s invece di 20 e il thread non si abbandona; un tempo scaduto mentre OmniRig si avvia o con la radio non in linea e' un avviso («la radio e' accesa e in linea in OmniRig?»), non un errore; i comandi arrivati in ritardo non partono piu' e un PTT acceso dopo il tempo massimo si spegne subito; dopo un tempo scaduto il cambio di frequenza non riprova altre due volte; l'oggetto del PTT si prepara al collegamento.
- **Olandese (Nederlands)** come settima lingua: interfaccia, Guida e Novita' tradotte (prima versione, da far rivedere a ON7KEC con `docs/traduzione-olandese.csv`); dove manca una frase compare l'inglese. Al primo avvio senza una lingua scelta, Aurora parte nella lingua del sistema.
- Schermata di avvio: nuova icona «MULTIMODE», sotto il nome la scritta «Multimode Ham Radio Station» e tutti i modi.
- **Rotore unico** in tutte le pagine (quello di PSK·RTTY·CW, con direzione corta e lunga del DX, ±2/±10, gradi): scheda mobile sopra la Stazione o finestra a parte per il secondo schermo.
- **Contest**: linee della griglia piu' visibili e colonne spostabili e ridimensionabili in Decodifiche e Log del contest (come il DX Cluster, stesso meccanismo condiviso).
- Icone grafiche (ingranaggio, aggiorna) al posto dei caratteri, centrate e piu' visibili (Satelliti, SSTV, Mappa DX, PSK/RTTY, rotore, menu dei modi).
- «Accendi» per le Yaesu come l'FT-2000: tre `PS1;` a 0, 0,3 e 1,5 s (prima due a 1 s esatto, al limite della finestra di accensione).
- Schermata di avvio con tutti i modi (anche JT4, FST4, FST4W, PSK, RTTY, CW, SSTV).
- **WSPR-2** (WSJT-X 3.3): radiofaro con potenza, «Tx Pct» e messaggi di tipo 1/2/3, decodificatore di wsprd verificato su 48 file audio con wsprd.exe di WSJT-X (risultati identici).
- **Rapporto**: il campo dei Comandi segue il rapporto che Aurora invia, preso dal segnale della stazione scelta come WSJT-X (prima restava fermo a -10); si puo' cambiare a mano (#38, F1DSZ).
- **Tasto destro sul nominativo** (Attivita' di banda, finestra Rx, DX Cluster): «Apri su QRZ.com»; in Attivita' di banda e finestra Rx anche «Metti in coda».
- **SSTV, compositore**: il testo e' centrato davvero e il riquadro di selezione avvolge le lettere (contorno, ombra e targhetta compresi); l'immagine non si deforma piu' nelle finestre basse, e quella trasmessa coincide con quella mostrata.
- Riquadro del nominativo: LoTW compare anche se la stazione non l'ha indicato su QRZ.com, preso dall'elenco pubblico dell'ARRL con la data dell'ultimo invio, una volta sola (tolto il fumetto doppio del browser sul nominativo).
- **FST4 e FST4W** (WSJT-X 3.3), periodi da 15 s a 30 minuti, verificati su 72 file audio con jt9.exe di WSJT-X; FST4 con le risposte automatiche come FT8.
- **Radiofaro FST4W** come WSJT-X 3.3: «NOMINATIVO LOCATORE dBm» (il tipo 3 senza la potenza), stessa potenza, «Tx Pct» e frequenza (1400-1600 Hz) di WSPR, periodi in trasmissione scelti con un tiro a caso per periodo (sotto il 40% mai due di fila), nessuna sequenza dei QSO sui messaggi ricevuti.
- **Invio degli spot WSPR e FST4W a WSPRnet**, facoltativo e spento di fabbrica come «Upload spots» di WSJT-X (Impostazioni › Servizi online): stessi campi, ritardo fino a 20 s, nuovi tentativi per un'ora; spento non parte niente. Cosa si manda e' in `docs/privacy.md`.
- La tendina del modo mostra solo i modi del gruppo scelto in alto (FT8: FT8, FT4, JT65, JT9, FST4, FST4W, WSPR; VHF: JT65, JT4, Q65, MSK144): prima li mostrava tutti e i due gruppi erano doppioni.

## 0.11.237 - 2026-11-11
- **Split vero (Hamlib, «Rig»): al cambio di banda la radio esce dallo split**; il VFO di trasmissione si porta sulla banda nuova e lo split si riaccende solo un attimo prima della trasmissione. Prima la radio restava in split subito dopo il cambio di banda.
- **Icona nuova «MULTIMODE»** in tutte le misure (Windows, Linux, macOS, app) e immagini dell'installatore con «Aurora — Multimode Ham Radio Station».
- **Installatore in olandese** e pagina «Dati che Aurora manda in rete» tradotta in tutte e sette le lingue.
- **JT65 B/C verificato con jt9.exe di WSJT-X 3.3**: sincronismo e SNR in VHF ora coincidono con WSJT-X (prima 4-6 dB piu' bassi); anche le decodifiche con analisi a priori entrano nella media.
- **Aurora diventa una stazione multimodo**: README, installatore, descrizioni e testi dell'app presentano ora FT8/FT4 insieme a JT65, JT9, Q65, MSK144, PSK, RTTY, CW e SSTV.
- **Un solo ramo**: il lavoro di sviluppo e' ora in main. Nuova pagina SSTV con spettro sottile largo come la ricezione, log QSO compatto accanto a Modo, impostazioni SSTV nella loro categoria con l'ingranaggio, pulizia dal rumore (Originale/Pulita nel visore), calibrazione della scheda audio, foto e immagini ricevute di esempio nell'installatore; ritocchi alla pagina PSK/RTTY/CW (macro, selettore di banda, barra di stato) e Esc ferma la trasmissione (due Esc fermano anche il CQ automatico).
- **Fox**: le righe delle stazioni Fox sono leggibili in Attivita' di banda e nella finestra Rx (messaggio intero, bandiera e paese della Fox, etichetta FOX); in FT8 il filtro dei falsi sui messaggi DXpedition e' quello di WSJT-X (`chkspecial8var`).
- **#45**: entrando nella pagina PSK·RTTY·CW e SSTV l'ascolto riparte sempre, anche dopo averlo spento.
- **Opzioni dei decodificatori di WSJT-X** in Impostazioni › Filtri › Decodifica: profondita' (Veloce, Normale, Profonda), «Single decode», media dei periodi e «Auto Clear Avg» (Q65), AP, ricerca profonda e livello «Aggressive» (JT65), «F Tol» per JT65, JT9, MSK144 e Q65. Le piu' usate sono anche pulsanti accanto al modo («Media» e «Auto ⟲» in Q65, «AP» e «Prof.» in JT65). Come in WSJT-X, la media di Q65 e' ora spenta di fabbrica.
- **MSK144**: il periodo T/R (5, 10, 15 o 30 s) si sceglie accanto al modo e si ricorda per banda; i messaggi brevi (R+rapporto, RRR, 73) si trasmettono e si decodificano solo con «Sh» acceso, e «Sh» esclude SWL, come in WSJT-X.
- **JT65**: sottomodi B e C (EME) con la ricerca del solo segnale piu' forte entro F Tol, e media dei periodi (fino a 64, con «Clear Avg»).
- **Guida**: nuova sezione «Collegare la radio: i controlli»; descritte le opzioni di decodifica, MSK144, i sottomodi JT65 e le righe Fox.

## 0.11.236 - 2026-11-11
- **DX Cluster**: tabella con la griglia; le colonne si spostano trascinando il titolo (o Alt+frecce) e si allargano trascinando il bordo (doppio clic: adatta al contenuto); ordine e larghezze restano, tasto destro → «Ripristina colonne».
- In trasmissione il modo e la frequenza non si cambiano ma i due pulsanti non si spengono piu' di colore: il clic viene solo ignorato.
- Pannello Comandi: tolto «Spot DX», doppione del pulsante del DX Cluster (che apre la finestra dello spot con DX, frequenza e modo).
- Riquadro del nominativo (QRZ.com/HamQTH) nel DX Cluster, in Attivita' di banda e nella finestra Rx: ora sta sopra tutto e si legge; prima finiva sotto le righe dell'elenco e sembrava in filigrana.
- Barra dei comandi: tolto «Cancella», doppione dei pulsanti «Pulisci» delle finestre dei messaggi; «Auto» sta in fondo alla barra di Ferma e Decodifica.
- Con le Impostazioni aperte gli avvisi (DXCC nuovo, orologio, messaggi brevi) si possono di nuovo chiudere: stavano nella pagina sotto, che con le Impostazioni aperte e' disattivata.
- **Orologio**: all'avvio la sincronizzazione aspetta che la rete risponda (riprova ogni 20 s per circa 10 minuti) invece di arrendersi al primo tentativo; mentre l'ora e' fuori tolleranza si ricontrolla ogni minuto, cosi' l'avviso sparisce appena l'ora e' giusta; l'ora si cambia con le API di Windows invece che con PowerShell.

## 0.11.235 - 2026-11-11
- **MSK144 come WSJT-X 3.3**: il ricevitore dei ping e' quello di WSJT-X (`msk144spd`/`msk144sync`, medie di 1-7 quadri), blocchi di 0,6 s ogni 0,3 s, filtro dei doppioni e SNR come `mskrtd`; frequenza Rx (1400-1600 Hz) e F Tol 50 Hz al posto di 1500 +-100 Hz fissi; messaggi brevi con la lista dei nominativi recenti anche in SWL. JT65 e JT9 ricevono ora frequenza Rx, tolleranza e analisi a priori dal motore.
- **JT65 e JT9 come WSJT-X 3.3**: JT65 con le soglie del livello «Aggressive» 4, due passate (2,5 poi 2,0) con l'ultima senza sottrazione, il filtro sulla correzione di frequenza, analisi a priori (tipi 1-7 secondo il punto del QSO, con l'interruttore a7/a8) e ricerca con la lista dei messaggi; JT9 prova prima la finestra della frequenza Rx con soglie ridotte, poi il resto con le soglie di WSJT-X (sync 1,0 e schk 1,5). F Tol 50 Hz come valore di fabbrica di WSJT-X (verificato con Ghidra).
- **Cat4OM nativo** (Impostazioni › CAT › «Cat4OM (insieme a Log4OM)»): Aurora e Log4OM comandano la stessa radio insieme attraverso Cat4OM, senza letture continue; un QSY fatto da Log4OM dagli spot viene seguito da Aurora. Frequenza, modo dati, PTT e split (vero se la radio lo dichiara, altrimenti simulato), chiave del gruppo con la prova `cat4om-sha256-minute-v1`.
- **Q65 come WSJT-X 3.3**: la media dei periodi prova prima la lista dei messaggi del QSO ed e' una media corrente su al massimo 4 periodi; una decodifica di un'altra stazione non cancella piu' la media; la deriva (Max Drift) si corregge in tutti i tentativi; la lista riconosce i nominativi con /P e /R.
- **OmniRig senza PowerShell**: Aurora parla con OmniRig direttamente via COM, come WSJT-X (verificato con Ghidra sul binario 3.3.0-beta6): niente piu' «PowerShell non avviabile / accesso negato» con antivirus o regole di Windows, niente finestra di OmniRig che ricompare, PTT su un canale suo che non aspetta i cambi di banda. Con una radio che accetta `Freq` si scrive `Freq`, come WSJT-X.
- TCI: chiudere ExpertSDR o Thetis non manda piu' rapporti di errore (avviso solo con 3 cadute in 2 minuti); l'errore 997 di Windows («operazione di I/O sovrapposta in corso») non chiude piu' il collegamento.
- **Linux (#41)**: si usa prima `rigctld` dell'Hamlib del sistema, lo stesso di WSJT-X e JS8Call della distribuzione, e solo dopo quello incluso (Hamlib 4.4 di Ubuntu 22.04, che serve all'AppImage). Su Debian 12 la radio che andava con WSJT-X non si collegava.
- **Split con OmniRig e TCI**: Rig (split vero, `SetSplitMode` come WSJT-X) e Fake It ora funzionano anche con OmniRig, e con TCI si possono scegliere nelle Impostazioni; se la frequenza Tx cambia durante la trasmissione la radio la segue subito (`setXIT` di WSJT-X).
- **Ritardo Tx regolabile** (Impostazioni › Generali, 0-0,5 s, predefinito 0,2 s come «Tx delay» di WSJT-X).
- «Cancella» manda anche il Clear a GridTracker e JTAlert, come WSJT-X.
- Wavelog: con il token v2 (`wl2_`) l'elenco delle stazioni ora si legge (`/api/v2/station`).
- PSK Reporter: alla chiusura di Aurora gli spot in coda vengono inviati (al massimo 2 s di attesa).
- Mappa DX: i colori dei quadrati cambiano subito, anche nelle finestre staccate; rotatore, la scelta «Personalizzato» mostra e salva i campi Da/A.
- **FT4 come WSJT-X 3.3**: i messaggi senza analisi a priori non vengono piu' scartati da filtri che WSJT-X non ha (bit dubbi, locatore, elenco nominativi); ricerca dei candidati di `getcandidates4` (soglia 1,18, fino a 200, finestra di Nuttall) con quelli vicini alla frequenza Rx provati per primi; limite di 5 s alla decodifica sui PC lenti.
- **FT8 come WSJT-X 3.3**: il segnale sulla frequenza Rx viene provato per primo e con soglia di sincronismo 1,1 (entro 3 Hz); OSD di profondita' 4 per le risposte del QSO vicine a Rx/Tx; la ricerca del ritardo segue il ritardo medio delle stazioni sentite (`avexdt`), cosi' i segnali con DT alto non si perdono.
- **Finestra Rx accesa di fabbrica**, come «Rx Frequency» di WSJT-X: mostra i messaggi intorno alla frequenza di ricezione, quelli diretti a noi e le proprie trasmissioni. Si spegne dal pulsante RX e la scelta resta (segnalazione #42).
- **PTT come WSJT-X**: si accende 200 ms prima dell'audio (era 100) e si spegne 200 ms dopo la fine (era 50): con un PTT lento l'inizio del messaggio non si perde e la radio non torna in ricezione prima dell'ultima rampa.
- CAT Hamlib: il modo scelto in «Modo» (dati/USB) si scrive anche al collegamento, non solo al cambio di frequenza; un errore nella lettura del modo (alcune Yaesu) non fa piu' ricollegare la radio.
- OmniRig: lo stato si rilegge ogni 10 secondi in sottofondo; una radio spenta non resta «collegata» e quando torna si ricollega da sola.
- TCI: un cambio di modo fatto sul pannello della SDR non viene piu' annullato subito da Aurora (come WSJT-X 3.3).
- Audio: schede che espongono solo campioni a 24 o 32 bit ora si aprono (prima «formato campioni non gestito»); un ingresso che smette di dare audio senza errori si riapre da solo dopo 3 secondi.
- **DX Cluster, pulsante «Spot DX»** anche nella pagina Stazione (FT8 e gli altri modi), come gia' nella pagina PSK/RTTY: apre la finestra dello spot con il DX del QSO, la frequenza della radio piu' quella di ricezione e il modo. Lo spot mandato compare subito nell'elenco con il proprio nominativo (prima si vedeva solo se un cluster collegato lo ripeteva).
- DX Cluster: la colonna UTC non e' piu' tagliata sul bordo destro.
- Impostazioni: il menu delle lingue si apre verso la pagina e non resta piu' coperto dalla barra laterale.
- **Split della radio (Rig e Fake It)**: non si attivava mai, perche' la frequenza audio di trasmissione non arrivava al CAT. Ora, come `setXIT` di WSJT-X, in FT8 e FT4 il VFO di trasmissione si sposta di (Tx/500)*500 - 1500 Hz e il tono audio dello stesso valore: l'audio resta tra 1500 e 2000 Hz e il segnale esce sulla frequenza scelta. Vale con il PTT dal CAT (Hamlib, TCI, FT-991 Link). **Da provare con la radio.**
- **Paesi DXCC come WSJT-X**: le entita' solo WAE di `cty.dat` (Sicilia, Turchia europea, Italia africana, Shetland, Vienna ITC, Bear Island) non sono piu' paesi: una stazione IU9 o IT9 e' Italia, non piu' un falso «nuovo DXCC»; non contano nei totali ne' nell'elenco dei paesi delle Automazioni.
- Suffissi operativi come WSJT-X: IU3ABC/R, /Q, /FD, /FF, /LT, /LGT restano del paese del nominativo (prima /R dava Russia, /FD Francia, /LGT Norvegia); davanti al nominativo restano prefissi veri (LT/IU3ABC e' Argentina).
- **PSK Reporter come WSJT-X**: lo stesso nominativo si segnala al massimo una volta ogni 5 minuti (sopra 49 MHz ogni volta), la coda parte ogni 2 minuti invece di 5 e si svuota anche alla chiusura.
- **GridTracker e JTAlert**: l'HaltTx «solo automatico» spegne Abilita Tx lasciando finire il messaggio in onda (prima fermava subito la trasmissione); «Cancella» manda il Clear e il Replay non rimanda piu' le righe cancellate.
- **Wavelog, token API v2** (`wl2_...`): invio con l'API v2 e la prova in «dry run» senza scrivere nel log, come WSJT-X 3.3; prima l'invio e la prova fallivano.
- **Trasmissione oltre i 15 secondi**: un tetto fisso di 15 s rifiutava ogni onda piu' lunga, quindi in JT65, JT9, JT4 e Q65 da 30 s in su la trasmissione non partiva; ora il limite e' il periodo meno il ritardo d'inizio.
- **Wait and Call con «Salta Tx1»**: la chiamata partiva da Tx2 e il controllo guardava solo Tx1, quindi non smetteva mai di chiamare; ora si ferma dopo 6,2 periodi come in WSJT-X.
- **Wait and Pounce**: una scelta del DX fatta dall'operatore (doppio clic, risposta in coda, DX scritto a mano) lo disarma, come in WSJT-X 3.3; prima il primo CQ sentito sostituiva il DX scelto.
- Trasmissione: se l'uscita audio si perde a meta' (scheda USB staccata, TCI fermo) l'esito e' un errore con la causa, non piu' «trasmesso».
- **FT8, piu' segnali deboli**: soglia di sincronismo 1,3 come in WSJT-X 3.3 (era 1,5 di JTDX) e messaggi del concorso EU VHF (tipo 5) decodificati.
- **Log ADIF**: PSK31, PSK63, Q65, FST4 scritti come modo padre (`PSK`, `MFSK`) con `SUBMODE`, come richiede ADIF e come fa WSJT-X: LoTW, ClubLog e QRZ non li rifiutano piu'.
- Pagina Fox col tema chiaro: la barra dei comandi della cascata (Bins/Pixel, Start, N Avg, Tavolozza, Spec) aveva il testo chiaro su fondo bianco e non si leggeva; ora segue l'aspetto scuro della scheda.
- **PSK, RTTY e CW: ascolto automatico**: entrando nella pagina l'ascolto parte da solo; si ferma e riparte dal menu Opzioni › Ascolto (tolta la barra «Avvia ascolto»).
- **Macro, sottoinsiemi**: l'editor ha i sottoinsiemi del menu «Subset» (testo, programma, frequenza, Auto CQ, macro, impostazioni del modo, rotore, RTTY, SSTV, CW, HELL); nuovi comandi eseguiti: `<FQ:kHz>`, `<SPLIT:0|1>`, `<ROTOR:gradi|SP|LP>`, `<EDITMACRO:nome>`, `<ALARM:testo>`, `<ACQ>`; gli altri comandi sono in elenco con «non ancora».
- **CW (nuova)**: nel menu «Modo» di PSK · RTTY · SSTV c'e' la CW. Trasmissione con un tono audio dai fronti arrotondati e velocita' in WPM (impostazioni del modo, comando `<WPM:n>` delle macro con i tasti F10-F12 a 15, 20 e 25 WPM); ricezione con un decodificatore a soglia adattiva che si adatta alla velocita' del segnale (crate `mode-digi`, prove di andata e ritorno a 12, 20 e 30 WPM, con rumore, tono diverso e squelch). Le frequenze CW sono nel selettore di banda.
- **Log PSK, RTTY e CW**: la frequenza e' quella vera del segnale (radio + tono); il log interno salva anche nome e QTH del corrispondente (nuova versione 4 del database, che si aggiorna da sola); la riga in corso in cima, i QSO piu' recenti sotto; un solo zero dopo la virgola nella frequenza.
- **Cascata PSK e RTTY**: di base 0-5 kHz (oppure 0-3,5 kHz dal menu Vista, «Cascata larga»).
- **PSK e RTTY, opzioni della Vista** (menu «Vista»): sottolinea il testo trasmesso, solo maiuscole, zero barrato, TX lampeggiante, linee sottili sulla cascata alle frequenze di RX (e TX in split) e rapporti di base 599 dopo ogni QSO. Di base sono accese: sottolineato, zero barrato, TX lampeggiante e rapporti 599. Nella Guida la voce «PSK e RTTY: pagina e opzioni della Vista».
- **PSK e RTTY, divisore regolabile**: il divisore fra la finestra di ricezione e quella di trasmissione si trascina (la proporzione resta salvata).
- **DX Cluster nei modi testuali**: nell'elenco dei modi c'e' anche PSK (comprende PSK31 e PSK63) e un nuovo filtro «Solo nuovi» mostra solo gli spot nuovi per la lista dei desideri. Nella pagina PSK e RTTY il clic su uno spot porta la radio in modo che il segnale cada sul tono di ricezione, mette il nominativo nel QSO e, se il commento dice «up N», sposta la trasmissione di N kHz (split nell'audio fino a 3,5 kHz; oltre serve lo split della radio, non ancora fatto).
- **PSK, RTTY, CW e SSTV in un solo posto**: in alto un solo pulsante «PSK · RTTY · SSTV» al posto di quattro; il modo si cambia dal menu «Modo» della pagina (scegliendo SSTV si apre la pagina SSTV) e, nella pagina SSTV, dal selettore del modo accanto al titolo. Il selettore di banda resta da solo, senza riquadro.
- **PSK e RTTY, tutto in una schermata**: la pagina sta nell'altezza della finestra senza scroll; RX/TX e la colonna di destra si dividono lo spazio e le liste (DX Cluster, Log) scorrono nel loro riquadro. Le macro hanno colonne fisse piu' corte e il selettore di banda sta a fianco.
- **Invia spot (PSK e RTTY)**: nella linguetta DX Cluster il pulsante «Spot DX» apre la finestra (nominativo, la tua stazione, frequenza in kHz, info) e manda lo spot a DXSummit; il motore accetta frequenza e testo scelti a mano (`freq_khz`, `info` nella rotta `/api/v1/spot/dxsummit`).
- **PSK e RTTY, cascata con RX e TX**: la ricezione e' una coppia di triangoli blu uniti da una linea (nell'RTTY i toni mark e space, negli altri modi la larghezza del segnale); con lo split acceso (Lock) compare la coppia rossa della trasmissione e un clic sulla cascata sposta la trasmissione, mentre la ricezione resta ferma; con Ctrl si sposta la ricezione.
- **PSK e RTTY, restyling scuro**: aspetto nello stile di Aurora al posto del grigio classico, macro a blocchetti in griglia, colonna di destra con le linguette DX Cluster e Log e il QSO in corso sotto.
- **SSTV, linea di posizione in trasmissione**: mentre si trasmette sull'anteprima scende una linea rossa che mostra a che riga si e' arrivati; la parte gia' inviata si scurisce un poco.
- **Banda e frequenze nei modi testuali e nell'SSTV**: le pagine «PSK e RTTY» e «SSTV» hanno il selettore di banda e frequenze (lo stesso dell'FT8) con le frequenze di chiamata dei piani IARU per PSK31/PSK63, RTTY e SSTV, con le righe delle regioni 1, 2 e 3; un clic porta la radio sulla frequenza. La tabella (`app/src/lib/bandplan.ts`) comprende anche la CW, pronta per quando ci sara' la sua pagina.
- **Cambio di modo: la frequenza segue il modo**: passando da FT8 a MSK144 (o a un altro modo VHF) dalla pillola VHF o dal menu del modo, la radio resta sui 40 m e il pulsante della frequenza mostrava 7,074 MHz mentre la lista era quella VHF. Ora, se la frequenza non e' del nuovo modo, Aurora porta la radio su quella della stessa banda, o sull'ultima usata nel gruppo, o sulla principale della tabella (MSK144: 6 m, 50,260 MHz).
- **PSK e RTTY, log di lato**: il bordo sinistro si trascina per allargarlo (la larghezza resta salvata) e il log riempie l'altezza disponibile, cosi' i dati non sono piu' tagliati; la matita (✎) apre la scelta delle colonne (modo, banda, frequenza, data, UTC, nominativo, paese, locatore, RST).
- **Barra in fondo solo per FT8**: nelle pagine SSTV, PSK e RTTY e Satelliti non compaiono piu' decodifiche, avanzamento del periodo e watchdog (restano volume, tema, ora e versione).
- **PSK e RTTY**: sotto la finestra di trasmissione i pulsanti «Trasmetti» e «STOP» (il PTT parte da solo con il metodo scelto in Impostazioni > Radio; prima si trasmetteva solo da Modo > TX, Ctrl+Invio, tasti F o Pausa).
- **Satelliti** (nuova pagina «Satelliti», crate `mode-sat`, richiesta di UN7MBV per RS-44): mappa del mondo con giorno e notte (terminatore), Sole e Luna, impronta radio e traccia a terra dei satelliti spuntati; elenco con spunte; dati del satellite scelto (longitudine, latitudine, quota, azimut, elevazione, distanza, velocita' radiale, orbita); **radar del cielo** con il passaggio; elenco dei **passaggi** (inizio, elevazione massima, fine, azimut); orologio UTC. Orbite con SGP4 e dati di CelesTrak (si rinnovano da soli ogni giorno). Catalogo con i transponder (ISS, RS-44, SO-50, FO-29, AO-7, CAS-4A/B), allargabile con `satelliti-utente.json`. **Doppler sulla radio** con Hamlib: ricezione sul VFO principale e trasmissione sul VFO di split, corrette ogni secondo, anche con il transponder lineare **invertente** (si sceglie la discesa e la salita segue). **Il rotore segue il satellite** in azimut ed elevazione, e prima del passaggio va dove sorgera'. Le mappe del mondo stanno nella cartella `maps` dei dati di Aurora.
- **SSTV**: le finestre di ricezione e trasmissione sono piu' piccole (almeno il 40% in meno).
- **Pagina «PSK e RTTY»**: menu (File, Modifica, Modo, Opzioni, Vista, Configura, Aiuto), barra dei comandi a 4 righe, finestre di ricezione e trasmissione, log di lato con la riga del QSO in corso, cascata che scorre con la scala in Hz e le bandierine (clic per sintonizzare), barra di stato con RX/TX, Sq, AFC, Lock, Snap, frequenza audio, velocita' e spostamento, modo, data e ora. Funzioni: **AFC** (segue la deriva), **Squelch** con soglia, **Lock** (trasmissione su un'altra frequenza), **Snap** (porta sul segnale), **Seek** e **Scan** a destra e a sinistra, **Memorie** 1-20, comandi di macro `<AFC..>`, `<SNAP..>`, `<SQUELCH..>`, `<LOCKTX>`, `<STARTSCAN>`, `<MEMW:n>`, `<MEMR:n>`. **Importa le macro** dai file dell'utente (menu File): le tue etichette, i colori e le macro per PSK31, PSK63 e RTTY.
- **Barra dei comandi** nella pagina «PSK e RTTY»: 4 righe per 12 tasti (F1-F12, Ctrl, Shift, Ctrl+Shift) a gruppi di 4, pulsanti colorati con etichetta, tasti della tastiera, clic destro per modificare (tasto, etichetta, colore, script, elenco dei comandi con spiegazioni nelle sei lingue), macro di base e per modo (PSK31/PSK63, RTTY), «Extended Bar», macro tasto grigio `Gray+`, CQ automatico. Motore delle macro (`<CALL>`, `<MYCALL>`, `<RSTS>`, `<TX>`, `<RX>`, `<RXANDCLEAR>`, `<MODE:..>`, `<BAUDRATE:..>`, `<SAVEQSO>`...); i comandi non ancora fatti (CAT, scansione, contest...) si segnalano.
- **PSK31, PSK63 e RTTY** (nuova pagina «PSK e RTTY», modo separato dai motori FT8; crate `mode-digi`): ricezione del testo, casella di trasmissione, macro con <MYCALL>, <CALL>, <RST>, <MYNAME>, <MYQTH>, frequenza di ricezione e di trasmissione, spostamento e velocita' RTTY. Stessa scheda audio e stesso PTT dell'FT8; rotte `/api/v1/digi` ed eventi `digi` (vedi `docs/api.md`). Tabelle di varicode e Baudot riprese da fldigi (GPL 3).
- **Menu nuovo, primo passo**: i modi in alto (FT8, VHF, RTTY, PSK, SSTV; CW e Satelliti in grigio), a destra le pagine del modo, Log · Mappa DX · Propagazione · Rotore e il menu delle impostazioni (Impostazioni, Guida, Novita').
- **SSTV**: pagina piu' larga; a fine trasmissione torna da sola alla ricezione; pulsante «TX» nella ricezione che trasmette l'immagine preparata e porta alla trasmissione.
- **SSTV** (nuova pagina «SSTV», modo separato dai motori FT8): riceve e trasmette Martin 1/2, Scottie 1/2/DX, Robot 36/72, PD 50/90/120/160/180/240/290 e Wraase SC2-180 con la stessa scheda audio e lo stesso PTT dell'FT8 (algoritmi ripresi da QSSTV di Johan Maes ON4QZ). In ricezione il modo si riconosce dal VIS, l'immagine si riempie riga per riga a risoluzione vera, il sincronismo si insegue riga per riga e l'inclinazione si corregge da sola; si puo' partire anche senza VIS. Il compositore prepara l'immagine da trasmettere: foto da file, trascinamento o Ctrl+V, inquadratura e ritocchi, testi con dieci caratteri inclusi, sfumature, contorni, ombre e riquadri, forme, cornici e barre di colore, maniglie per spostare e ruotare, annulla e ripeti, modelli con nominativo, rapporto, locatore e data. «Trasmetti» con avanzamento e «Ferma». Sotto, le cronologie delle ultime 200 immagini ricevute e delle ultime 20 trasmesse, con «Rispondi». Nuova scheda «SSTV» nelle Impostazioni.
- **Colori dei quadrati della Mappa DX** (richiesta #40): «Quadrato lavorato» e «Quadrato confermato» si scelgono in Impostazioni › Colori (gruppo Mappa DX), anche nella legenda e nella mappa del mondo; «Ripristina colori» li rimette giallo e verde.
- FT8, controllo del locatore: come in WSJT-X non scarta piu' le risposte deboli che contengono il proprio nominativo o quello del DX (salvo i tipi a priori del proprio QSO).
- OmniRig: l'oggetto non si butta piu' dopo un errore (a radio spenta OmniRig si chiudeva e riapriva la finestrella a ogni lettura) e si lascia quando il CAT si stacca o si passa a Hamlib, cosi' OmniRig libera la porta della radio.
- CAT Hamlib: lo split vero si riapplica davvero dopo la riconnessione della radio (il controllo avveniva prima che la radio risultasse collegata).
- PSK Reporter in tempo reale: i rapporti arrivati dal flusso piu' vecchi di 3 ore non restano piu' nella mappa; con un nominativo con «/» (IU3ABC/P) resta solo la richiesta ogni 5 minuti.
- Audio: solo la scheda assente (radio spenta, USB staccato) e' un'attesa normale; una scheda che c'e' ma non si apre (occupata, formato rifiutato) torna a essere un avviso nei rapporti.
- Guardiano: una finestra che non risponde mai fin dall'avvio viene segnalata dopo 120 secondi (prima, con la correzione dell'avvio lento, non lo era piu').
- Wavelog/Cloudlog: le reti di casa (`.lan`, `.home.arpa`, Tailscale 100.64-127, IPv6) non danno piu' l'avviso su http://, che compare una volta per avvio e non a ogni QSO.
- Impostazioni › Servizi online: la nota di PSK Reporter dice anche del flusso in tempo reale `mqtt.pskreporter.info`, che come pskreporter.info vede nominativo e indirizzo IP (sei lingue); aggiornate anche la pagina della privacy e `docs/api.md`.

## 0.11.234 - 2026-11-11
### Corretto
- **FT8, controllo del locatore come WSJT-X**: la tabella `chkgridvar` di WSJT-X 3.3.0-beta6 (regole per prefisso e locatore, dal decoder di JTDX) e' tradotta in Rust e verificata su 1.048.000 casi contro la funzione originale di `jt9.exe`: risposte identiche. Sostituisce in FT8 il controllo largo a distanza (5500 km dal centro del paese) e vale, come in WSJT-X, solo sui messaggi dubbi (qualita' bassa, SNR sotto -20,5 dB, DT fuori da -0,5..1,9 s, analisi a priori) e sui CQ diretti. In FT4 WSJT-X non la usa e resta il controllo di prima.
- **PSK Reporter in tempo reale** (segnalazione #39): dopo aver chiamato i rapporti arrivavano in Aurora dopo qualche minuto, in GridTracker dopo pochi secondi. Aurora chiedeva a PSK Reporter una volta ogni 5 minuti (il limite della sua richiesta pubblica); ora ascolta anche il flusso pubblico MQTT `mqtt.pskreporter.info` (lo stesso di GridTracker, senza account, solo i rapporti sul proprio nominativo) e li unisce a quelli della richiesta, senza doppioni. Mappa DX, Bande aperte e Propagazione si aggiornano ogni 10 secondi invece di 60. Si spegne con l'interruttore di PSK Reporter in Impostazioni.
- Cascata: se l'ingresso audio scelto per nome non c'e' ancora all'avvio (radio spenta, USB staccato) non e' piu' un errore da segnalare: si riprova ogni 5 secondi e l'avviso resta sullo schermo.
- Blocchi audio persi (causa `Xrun`): la cattura chiede alla scheda un buffer di circa 40 ms invece di quello predefinito (10 ms in modalita' condivisa); se la scheda lo rifiuta si torna al predefinito.
- Blocco del programma «attivo da 20 s»: il guardiano considerava la finestra gia' battente alla partenza e scambiava l'avvio lento di WebView2 per un blocco; ora aspetta il primo battito vero della finestra.
- Sessione PowerShell che non risponde (OmniRig, PTT): nel registro si legge quale comando era.
- **OmniRig, collegamento a intermittenza e finestrella che si riapre di continuo** (segnalazione #38 di F1DSZ): ogni lettura o cambio di frequenza lanciava un PowerShell nuovo che creava l'oggetto OmniRig e usciva, e OmniRig si chiude e si riapre (con la sua finestrella) quando l'ultimo cliente se ne va. Ora una sola sessione tiene aperto l'oggetto per tutto il collegamento, come WSJT-X, e se OmniRig viene riavviato l'oggetto si ricrea da solo. Il cambio di frequenza con OmniRig usa anche la radio 2 quando e' scelta (prima scriveva sempre la radio 1).
- Uscita audio per la trasmissione: se la scheda scelta non c'e' ancora all'avvio (radio spenta, USB staccato) e' un'attesa normale e non finisce piu' nei rapporti degli errori, come il «Not found» di WSJT-X; l'uscita si riapre da sola quando la scheda compare.

## 0.11.233 - 2026-11-11
### Corretto
- Un clic sulla cascata in sola ricezione non sposta piu' la frequenza di trasmissione se «Hold Tx Freq» e' acceso.
- CAT: dopo che la radio e' stata ricollegata lo split vero scelto viene rimesso e un ritorno di frequenza dello split simulato rimasto in sospeso non vale piu'.
- Elenchi che crescevano senza fine in sessioni lunghe: collegamenti gia' fatti, schede delle stazioni; i due registri del motore (`native-decodes.log`, `native-parity.log`) passano a `.old` oltre 20 MB.
- Elenco dei nominativi conosciuti: un file che c'e' ma non si legge non viene piu' riscritto vuoto, e l'elenco pieno viene detto nel registro. `cty.dat`: i paesi con l'intestazione non valida sono contati e detti nel registro.
- Wavelog/Cloudlog: avviso nel registro se l'indirizzo e' `http://` verso Internet (la chiave API viaggerebbe in chiaro).
- **Installatore in sei lingue**: oltre a italiano e inglese anche tedesco, francese, spagnolo e portoghese (scelti dalla lingua di Windows); nella testata il titolo parte dal bordo sinistro e il logo sta a destra.
- **Chi usa LoTW, tre limiti tolti**: l'elenco su disco si legge subito all'avvio (prima delle prime decodifiche; nel thread resta solo il download) e le righe dello Storico ricevono la data dell'ultimo invio a ogni lettura, con l'elenco di quel momento, e mostrano la stessa barra sotto il nominativo.
- **Chi usa LoTW** (richiesta di EA4HOS, issue #36): in Attivita' di banda e nella Finestra RX il nominativo di chi trasmette ha una barra colorata sotto se la stazione ha mandato log a LoTW negli ultimi mesi scelti; il suggerimento dice la data dell'ultimo invio. Aurora scarica l'elenco pubblico dell'ARRL all'avvio (se la copia ha piu' di 24 ore) e poi una volta al giorno; se il download fallisce resta la copia vecchia. In Impostazioni, scheda Colori: interruttore (acceso), colore e mesi (3, 6, 12 di base, 24, qualunque). Sei lingue e passo nella Guida.
- **Cascata, «Spec: Off»** (segnalato da ON7KEC, issue #34): con lo spettro su «Off» spariva la curva ma restava l'area nera con la griglia; ora l'area si nasconde in ogni disposizione e la cascata prende tutta l'altezza. Tornando a Current o Cumulative l'altezza di prima ritorna.
- **Contest, ordine delle decodifiche** (richiesta di ON7KEC dopo il contest DARC FT4): accanto al titolo il selettore «Ordine: Valore / Ora». «Valore» tiene l'ordinamento per punti ma mostra solo gli ultimi due periodi, cosi' chi non si sente piu' non resta in cima; «Ora» mostra tutto in ordine di tempo, la piu' recente in fondo, con scorrimento automatico finche' non si sale a leggere. La scelta si ricorda; suggerimenti, sei lingue e passo nella Guida. La stella (stazione consigliata) vale solo per chi si sente negli ultimi due periodi, anche in «Ora».
- **Contest, il log non si perde piu' a fine gara**: finita la gara il log del contest restava legato all'edizione successiva e i QSO dell'edizione appena chiusa venivano tolti dal file (anche cambiando a mano inizio e fine). Ora Aurora non toglie mai QSO da sola; l'edizione appena finita resta quella attuale per due giorni, cosi' la fase «finito» e il suo avviso compaiono davvero. Il log e' uno per edizione (`log-<contest>-<giorno d'inizio>.json`): i contest settimanali e mensili non finiscono piu' in un unico file; i log per anno delle versioni precedenti si leggono ancora.
- **Contest su piu' bande**: chi era gia' a log su un'altra banda veniva ignorato (anche da «Rispondi a tutti» e Wait and Pounce); in contest «gia' lavorato» vale ora per banda, come le regole dei contest.
- **Contest, numero progressivo**: il seriale del motore andava avanti anche con un QSO che il log del contest scartava (fuori orario o dalla pagina Stazione) e «Azzera» non lo faceva ripartire; ora e' sempre QSO nel log del contest + 1. Chi ripete lo scambio con un locatore che comincia per R (RO51) non rende piu' «incerto» il QSO.
- **Contest, file per lo sponsor**: uno scambio mancante non diventa piu' un valore inventato (001, 59, ZZ00): nel Cabrillo resta «-» e il controllo prima dell'invio lo segnala; i QSO su bande non ammesse restano fuori dal file, con l'avviso; CATEGORY-MODE dai modi del log (DIGI per FT8/FT4); CATEGORY-TIME e CATEGORY-OVERLAY nuovi nelle impostazioni, scritti solo se scelti.
- **Contest, decodifiche**: in «Valore» prima i messaggi a cui si puo' rispondere (CQ, QRZ e chi chiama me), poi i QSO fra altre stazioni; nuovo interruttore «Solo CQ» (si ricorda); l'etichetta «doppio» dice su quali bande la stazione vale ancora e il doppio clic su un doppio chiede conferma; tabellina di QSO, punti e moltiplicatori per banda sotto gli avvisi; F1-F4 non agiscono mentre si scrive in un campo o con una finestra aperta. Sei lingue e passi nella Guida.
- **Contest, il log non si perde piu' a fine gara**: finita la gara il log del contest restava legato all'edizione successiva e i QSO dell'edizione appena chiusa venivano tolti dal file (anche cambiando a mano inizio e fine). Ora Aurora non toglie mai QSO da sola; l'edizione appena finita resta quella attuale per due giorni, cosi' la fase «finito» e il suo avviso compaiono davvero. Il log e' uno per edizione (`log-<contest>-<giorno d'inizio>.json`): i contest settimanali e mensili non finiscono piu' in un unico file; i log per anno delle versioni precedenti si leggono ancora.
- **Contest su piu' bande**: chi era gia' a log su un'altra banda veniva ignorato (anche da «Rispondi a tutti» e Wait and Pounce); in contest «gia' lavorato» vale ora per banda, come le regole dei contest.
- **Contest, numero progressivo**: il seriale del motore andava avanti anche con un QSO che il log del contest scartava (fuori orario o dalla pagina Stazione) e «Azzera» non lo faceva ripartire; ora e' sempre QSO nel log del contest + 1. Chi ripete lo scambio con un locatore che comincia per R (RO51) non rende piu' «incerto» il QSO.
- **Contest, file per lo sponsor**: uno scambio mancante non diventa piu' un valore inventato (001, 59, ZZ00): nel Cabrillo resta «-» e il controllo prima dell'invio lo segnala; i QSO su bande non ammesse restano fuori dal file, con l'avviso; CATEGORY-MODE dai modi del log (DIGI per FT8/FT4); CATEGORY-TIME e CATEGORY-OVERLAY nuovi nelle impostazioni, scritti solo se scelti.
- **Contest, decodifiche**: in «Valore» prima i messaggi a cui si puo' rispondere (CQ, QRZ e chi chiama me), poi i QSO fra altre stazioni; nuovo interruttore «Solo CQ» (si ricorda); l'etichetta «doppio» dice su quali bande la stazione vale ancora e il doppio clic su un doppio chiede conferma; tabellina di QSO, punti e moltiplicatori per banda sotto gli avvisi; F1-F4 non agiscono mentre si scrive in un campo o con una finestra aperta. Sei lingue e passi nella Guida.
- **Finestra RX, «×N» delle mie trasmissioni ripetute**: il badge non sposta piu' la bandiera, che resta nella stessa colonna di tutte le altre righe; «×N» sta a fianco, a sinistra della bandiera.
- **«Pulisci» in Attivita' di banda e nella Finestra RX** (richiesta di UN7MBV): un pulsantino accanto a «Filtro» e «Nuovi ↑» svuota solo la propria finestra; «Cancella» della barra dei comandi continua a svuotarle tutte e due. Suggerimento, sei lingue e passo nella Guida.

## 0.11.232 - 2026-11-10
- **PTT che non parte** (segnalato da chi usa Aurora con Hamlib, es. IC-7300): una lettura mancata della radio (modo, frequenza, timeout) non scarta piu' il PTT, che si prova lo stesso; se la radio non risponde lo dice l'errore del comando. Se il PTT non parte o non si spegne, in alto compare un avviso con il motivo e il rimando a Impostazioni > Radio e «Test PTT» (prima restava solo nel log).
- **Menu dei contest in ordine di data**: in ogni categoria (HF, Field Day, VHF e oltre) i contest sono ordinati per data di inizio, dal piu' vicino; senza data in fondo.

## 0.11.231 - 2026-11-10
- **Contest: il TX resta sempre acceso** (richiesta di IU3WJQ): in gara Abilita Tx e Auto CQ non si spengono da soli; finito un QSO (o se il DX risponde a un altro, o con il watchdog) si libera la stazione e si torna subito al CQ, e il CQ continua finche' nessuno risponde. Ferma solo l'operatore (STOP TX, Esc).
- **Contest con messaggi standard (DARC FT4...)**: all'attivazione «Salta Tx1» si spegne da solo, cosi' il primo messaggio porta il locatore e lo scambio (rapporto + locatore) parte per intero.

## 0.11.230 - 2026-11-10
- **Ricerca nelle Impostazioni** (richiesta di Luc, issue #17): il campo «Cerca nelle impostazioni» in alto trova ogni singola opzione in tutte le schede, nella lingua in uso, senza badare a maiuscole e accenti; un clic apre la scheda giusta e illumina l'opzione. I testi si leggono dalle schede stesse, quindi non ci sono elenchi da tenere aggiornati.
- **Griglia lavorata ma non confermata = griglia nuova** (richiesta di Luc, issue #17): nuova casella in Impostazioni › Colori › «Già lavorati», come «Hunting: New + Unconfirmed» di GridTracker; vale per «griglia nuova» e «griglia nuova sulla banda», nei colori, nel filtro di Attività di banda e nelle Automazioni, se il log dice le conferme (LoTW o QSL).
- **Impostazioni in ordine**: le schede sono divise in gruppi con un titolo (Stazione, Operare, Aspetto e avvisi, Log e servizi, Accesso e assistenza) al posto dell'elenco unico con «Funzioni di Aurora».
- **Guida**: le voci che mandavano alla scheda «Notifiche» (che non c'e' piu') ora indicano la scheda giusta: «Colori» per «Paese lavorato ma non confermato = DXCC nuovo», «Avvisi» per i suoni e per i toast (segnalato da Luc, issue #17).

## 0.11.229 - 2026-11-10
- **Rotore d'antenna** (Hamlib rotctld): nuova pagina «Rotore» con una rosa dei venti grande e cliccabile (ago dell'antenna, destinazione tratteggiata, segni della stazione DX per il percorso corto e la via lunga), letture grandi di antenna e destinazione e pulsanti «Gira», «Via lunga», «Ferma», passi di ±2° e ±10° e gradi a mano; si stacca in una finestra a parte. Nuova scheda «Rotore» nelle Impostazioni: Aurora lancia rotctld (modello con ricerca, porta, velocita') o si collega a un rotctld gia' acceso (di base 127.0.0.1:4533); la posizione si rilegge ogni secondo e il collegamento caduto si rifa' da solo.
- **Filtri «su nuova banda»** (issue di avllucken): in Attivita' di banda «Nuova griglia sulla banda» e gli altri filtri «sulla banda» comprendono anche la novita' assoluta (una griglia nuova e' nuova anche sulla banda); prima la scartavano e le decodifiche erano meno di quelle di GridTracker.
- **Finestra RX**: il «×N» delle trasmissioni ripetute sta prima della bandiera, a 7 px.
- **Sorgenti di QSSTV e fldigi** come sottomoduli in `terze-parti` (solo sorgenti GPL di riferimento).

## 0.11.228 - 2026-11-10
- **Cascata in trasmissione**: mentre si trasmette la cascata si ferma invece di scorrere nera; alla ripresa una riga gialla segna la pausa. Nel menu «Spec» la voce «Spento» nasconde lo spettro; la barretta per cambiarne l'altezza e' piu' visibile. Tra le impostazioni consigliate di FT-991 e IC-9700: shift dei ripetitori (ARS/DUP) e split spenti.
- **Doppio schermo**: chiudendo la finestra principale si chiude tutta Aurora, comprese le finestre a parte sul secondo schermo (prima restavano aperte e Aurora non usciva).
- **DX Cluster, filtro «Spotter»** (Luc ON7KEC): accanto a banda e modo si scelgono i continenti di chi manda lo spot; «Solo il mio continente» mostra cosa si sente dove sei.
- **MSK144 sulla cascata** (UN7MBV): le barre Rx e Tx sono centrate sulla frequenza (1000-2000 Hz attorno ai 1500), non piu' da 1500 a 3500 come se fosse FT8; la Finestra RX mostra ±100 Hz.

## 0.11.227 - 2026-11-10
- **Finestra RX**: bandierina e paese in colonna su tutte le righe, ora/dB/messaggio a misura fissa.
- **Nominativo di chi trasmette in grassetto** (Luc ON7AVL): in Attivita' di banda e nella Finestra RX il nominativo di chi manda il messaggio e' in grassetto, cosi' si trova subito; l'ordine del messaggio non cambia.
- **Righe Tx** (Luc ON7KEC): hanno l'ora dell'inizio del periodo come i messaggi ricevuti (13:14:45 e non 13:14:46).
- **Eta' dei messaggi** (Luc Buytaert): parte da 0 s quando il messaggio compare, come in GridTracker; il blocco nuovo e quello di prima si distinguono subito (15 s di differenza in FT8). L'ora UTC nel suggerimento resta l'inizio del periodo.

## 0.11.226 - 2026-11-10
- **Finestra RX**: colonne larghe quanto il contenuto, il messaggio subito dopo l'ora e i dB e mai tagliato (nella 0.11.225 la riga Tx finiva con i puntini).
- **Cartolina dell'aggiornamento nel tray**: tolti i passi «Scarico › Controllo › Installo › Riavvio», che non si vedevano mai accendere perche' la cartolina si chiudeva prima; restano la barra e il messaggio.
- **Primo avvio con una versione vecchia**: prima compare solo la locandina della versione nuova («Prima di iniziare installa la versione piu' recente»); la guida iniziale parte quando Aurora si riapre aggiornata, o subito con «Piu' tardi». Prima le due finestre si aprivano una sopra l'altra.

## 0.11.225 - 2026-11-10
- **Pulsante Auto** (richiesta di Luc): spento e in prova a vuoto, il clic chiede subito sulla Stazione se accendere il modo reale (la stessa conferma di sicurezza delle Impostazioni); con «Si'» parte in modo reale, poi i clic accendono e spengono senza domande.
- **STOP TX**: nel pannello Trasmissione il riquadro RX, mentre si trasmette, diventa il pulsante rosso «STOP TX (Esc)» (prima diceva solo «TX» e non si capiva che fermava); appena fermato torna RX.
- **Mappe, quadrati lavorati** (segnalato da Luc): cambiando banda sulla radio la mappa mostra subito i quadrati lavorati della banda nuova (prima restavano quelli della banda di prima).
- **OmniRig**: se non e' installato la scheda Radio lo dice («non installato») con il link per scaricarlo e il consiglio di usare Hamlib; l'errore e' riconosciuto in tutte le lingue di Windows.
- **Compilazione**: copia di riserva di cty.dat quando country-files.com non risponde.
- **Mappe, «Solo chi mi sente»** (segnalato da Luc): mostra le linee verso chi ti ha ricevuto su PSK Reporter anche con la propagazione spenta; prima con «Linee» e «Solo chi mi sente» accesi non si vedeva nessuna linea.
- **Suono del QSO a log** (richiesta di Luc): si sceglie in Impostazioni > Avvisi, «QSO a log», come gli altri avvisi (un suono, la voce, un proprio file o nessun suono); di fabbrica resta la fanfara.
- **CQ e novita'**: ogni casella mostra solo nominativo, bandierina e paese (messaggio, rapporto e ora nel suggerimento); una stazione che non si sente da 15 minuti sparisce da sola.

## 0.11.224 - 2026-11-10
- **Hamlib, PTT**: se rigctld manda in ritardo la risposta di una lettura precedente, lo spegnimento del PTT non fallisce piu' al primo tentativo (dai rapporti: «risposta inattesa a "T 0": 0»): la riga vecchia si scarta e vale la risposta vera.
- **TCI, chiusura**: Aurora chiude il collegamento con la SDR in modo ordinato, cosi' l'ultimo comando («Spegni», PTT spento) arriva anche se la SDR sta ancora mandando sensori e audio (prima a volte andava perso).
- **Prove**: le due prove del TCI che fallivano ogni tanto sono di nuovo stabili.

## 0.11.223 - 2026-11-10
- **Automazioni**: «Griglia su nuova banda», «Nuovo nominativo» e «Nominativo su nuova banda o modo» ora si salvano (il motore le rifiutava e non salvava nessuna regola; segnalato da Luc ON7KEC); «Nuova stazione» si chiama «Nuovo nominativo».
- **Finestra RX e Attivita' di banda**: di fabbrica i messaggi a me e della stazione del QSO si vedono in tutti e due gli elenchi (prima con la Finestra RX aperta sparivano da Attivita' di banda e sembrava un errore); chi li vuole solo nella Finestra RX accende «Messaggi del QSO solo nella Finestra RX» in Impostazioni > Filtri.
- **Testi**: l'interfaccia e la Guida non fanno piu' paragoni con altri programmi; i pulsanti della cascata si chiamano «Stile compatto» e «Stile veloce».
- **Eta' dei messaggi** (richiesta di Luc): a scelta, in Attivita' di banda e nella Finestra RX la prima colonna mostra quanto e' vecchio il messaggio (45 s, 3 min) invece dell'ora UTC, con l'ora nel suggerimento (Impostazioni > Filtri).
- **Messaggi nuovi in fondo** (richiesta di Luc): pulsantino «Nuovi ↑/↓» nella barra del titolo di Attivita' di banda e della Finestra RX, e la stessa scelta in Impostazioni > Filtri, separata per i due elenchi.
- **Scorrimento**: l'elenco torna all'ultimo messaggio dopo che le righe nuove sono disegnate (la Finestra RX non sempre scorreva); «Inverti colore» cambia solo i colori e non sposta piu' le righe del QSO in fondo.
- **Impostazioni > Filtri**: riquadri separati per Attivita' di banda, Finestra RX e cio' che vale per tutti e due.
- **Agente nel tray**: menu, cartoline e barra dell'aggiornamento nella lingua scelta in Aurora (prima sempre in italiano; richiesta di Luc). I messaggi dell'autore usano la stessa lingua, poi l'inglese.
- **TCI**: il cursore Pwr non cerca piu' una scheda di Windows chiamata «TCI (alla radio)» a ogni trasmissione (due righe di errore per periodo nel registro); con il TCI la potenza la regola la SDR.
- **Avvisi dell'audio**: in trasmissione non compare piu' «L'ingresso audio e' muto da troppo tempo» (molte radio mettono a zero l'audio USB in TX; segnalato da Luc), ne' l'ingresso saturo o debole.
- **Senza CAT**: con «Nessuno (senza CAT, frequenza a mano)» il display della radio non compare piu' (non aveva niente da mostrare); torna scegliendo Hamlib, OmniRig o TCI.

## 0.11.222 - 2026-11-10
- **Aggiornamento**: se Aurora controlla mentre GitHub sta ancora allegando l'installatore alla release, non resta piu' per un'ora su «la release non ha il pacchetto di installazione con la sua firma»: al momento di scaricare richiede subito la release.

## 0.11.221 - 2026-11-10
- **Dipendenze aggiornate**: librerie Rust alle ultime versioni compatibili (`cargo update` in `core` e `desktop/src-tauri`); interfaccia con @tanstack/react-query 5.107, zustand 5.1, d3-geo 3.1.2, vite 8.3.7, vitest 5.1, @vitejs/plugin-react 6.3; servizio dei rapporti con wrangler 4.159 e @cloudflare/workers-types 5. Nessun cambiamento nell'uso.

## 0.11.220 - 2026-11-10
- **Hamlib**: su Windows, se `rigctld.exe` sparisce (di solito l'antivirus), il pulsante «Ripristina Hamlib» nella scheda Radio lo riscarica dalla release ufficiale 4.7.2 con impronta SHA-256 controllata. Su Linux Hamlib e' dentro l'AppImage e obbligatorio nel .deb; la compilazione si ferma se manca.
- **Blocchi**: le finestre a parte si aprono senza fermare la finestra principale (blocchi «apertura di una finestra a parte» della 0.11.219); il rapporto di un blocco elenca le ultime attivita' della finestra.
- **Audio**: con la radio spenta o il cavo USB staccato all'avvio la trasmissione non resta piu' spenta: riparte da sola sulla stessa scheda appena la radio si accende.
- **Decodifica**: un processore resta libero per audio, CAT e finestra, i thread sono a priorita' piu' bassa e non si ricreano a ogni periodo.
- **Attivita' di banda**: dopo un cambio di banda non si perdono piu' i primi messaggi della banda nuova.
- **PC lento**: l'avviso suggerisce anche di spegnere a7/a8; nuova voce della Guida «Che computer serve».
- **Rapporti**: tipo di computer (processore, core, memoria) con il segnale giornaliero e con gli errori; il PTT fermo nei primi secondi dopo il collegamento non e' piu' un errore.

## 0.11.219 - 2026-11-09
- **Mappa del pannello Log**: sempre sulla banda in uso, una riga sola di comandi (Linee, Chi chiama chi, Solo chi mi sente, Nominativi), niente legenda ne' coordinate al passaggio; si apre gia' della misura giusta (niente mappa «fantasma»); tolto dalla Mappa DX il riquadro degli spot, la durata e' tra le opzioni.
- **QSO a log**: con la Mappa aperta il pannello passa da solo al Log (o «Log interno»), mostra la riga che lampeggia e torna alla Mappa; l'animazione riconosce la riga dal nominativo.
- **Selettori**: banda e frequenza piu' leggibili con sfondo pieno nei due temi; il modo diventa grigio in trasmissione.
- **Contest**: spento e' pulito (niente schede ne' frequenza); RX/TX quadrato a fondo pieno e centrato, pulsanti senza pallini, Abilita Tx e Auto CQ rossi da accesi, STOP TX con Esc, moltiplicatori con prefisso e nominativo in colonne fisse.
- **Ricarica**: niente pagina vuota ricaricando sul Contest; un errore in una pagina non svuota piu' tutta l'interfaccia.
- **Prestazioni**: Attivita' di banda disegna prima le righe visibili e non impagina quelle fuori schermo; con la finestra nascosta si fermano le misure periodiche.

## 0.11.218 - 2026-11-09
- **Contest, tastiera**: F1 Auto CQ, F2/F3/F4 scambio, R + scambio e chiusura; Esc ferma, doppio Esc cancella il QSO; i tasti sono scritti accanto ai pulsanti.
- **Contest, pagina**: frequenza e quadratino RX/TX sopra le decodifiche (clic su TX ferma, su RX cancella il QSO); «Come funziona» con il riassunto del regolamento e un QSO d'esempio; Abilita Tx e Auto CQ rossi quando accesi; tolta la scritta Fox/Hound (vietato da tutti i regolamenti, il blocco resta); moltiplicatori 4 per riga con legenda a quadratini nel titolo; tabella con dB, Hz, km, Novita' e Valore a sinistra.
- **Avvisi in primo piano**: messaggi a scomparsa, avviso del DXCC nuovo e schede della stazione sopra le Impostazioni.
- **Ricarica**: ricaricando la pagina si resta dove si era (l'apertura di Aurora parte sempre dalla Stazione).

## 0.11.217 - 2026-11-09
- **Paesi non confermati** (richiesta di Luc): a scelta, un paese lavorato ma non confermato (LoTW o QSL nel log) resta «DXCC nuovo», nei colori, nel filtro e nelle Automazioni.
- **Mappa DX**: banda in uso di base, «Solo chi mi sente» (solo le linee di PSK Reporter), nominativi visibili al passaggio del mouse, linea rossa verso la stazione chiamata in trasmissione; la linguetta Mappa del pannello Log e' la Mappa DX completa.
- **Finestra RX**: torna all'ultima riga anche dopo il doppio clic (cambio della frequenza RX) e con le righe Tx.

## 0.11.216 - 2026-11-09
- **Aggiornamento**: l'installatore parte anche sui PC dove PowerShell non e' nel PATH (dai rapporti: «installatore non avviato: program not found»).
- **Rapporti degli errori**: niente piu' falsi «programma bloccato» e panic nei secondi in cui Aurora si chiude per aggiornarsi; non si mandano piu' «radio non collegata» e l'uscita audio che Windows rifa' e Aurora riapre da sola.
- **Contest, moltiplicatori**: tessere colorate per stato (nuovo, nuovo qui ma preso su un'altra banda, gia' preso qui, stazione gia' lavorata) con la legenda; nelle decodifiche le stazioni gia' lavorate sulla banda sono depennate.

## 0.11.215 - 2026-11-09
- **Nuovo stato nelle Automazioni**: «Nuovo stato (USA)» e «Stato sulla nuova banda (USA)» anche come regole di Auto.
- **Stato nel log**: lo stato del corrispondente si salva nel log di Aurora (dalla ricerca QRZ/HamQTH e dagli ADIF importati) e va nel record ADIF; gli stati lavorati uniscono il log di Aurora e Log4OM.
- **Contest**: nel log del contest entrano solo i QSO avviati dalla pagina Contest e fatti durante la gara (quelli di prima si tolgono da soli); chi non fa il contest entra non valido a 0 punti e il Cabrillo lo scarta; riga per chiudere il QSO con i messaggi normali; tasto destro sul log (valido, incerto, non in contest).
- **Pagina Contest**: colonne fisse con griglia e titoli a sinistra, selettore delle frequenze accanto alle schede, bande del consiglio cliccabili, QSO e log a sinistra, moltiplicatori a tessere, «Consigli e ritmo» compatto.
- **Voce degli avvisi**: frasi rifatte con Kokoro (licenza libera Apache 2.0), voci femminili; il tedesco usa le frasi inglesi.
- **DX Cluster**: tolta la riga «Radio portata su…» sopra la tabella.

## 0.11.214 - 2026-11-09
- **Mappa nel pannello Log**: nominativi accanto alle stazioni nel colore della novita', clic per chiamare, zoom (rotella e +/-), trascinamento; si pulisce a ogni cambio di frequenza.
- **Coda TX**: i nominativi in coda si cliccano per passare subito a loro; il pulsantino » passa al primo della coda.
- **Suoni**: per ogni avviso la voce (Ava: frase dell'avviso e nominativo con l'alfabeto fonetico, nella lingua di Aurora o in inglese) o un proprio file WAV/MP3.
- **Avviso del DXCC nuovo**: compare una volta sola per stazione, anche cambiando pagina; si sceglie dove mostrarlo e con quale suono.
- **Nuovo stato (USA)**: pillole «Nuovo stato» e «Stato sulla nuova banda» in Attivita' di banda (stato da QRZ/HamQTH, stati lavorati dal log di Log4OM).
- **Automazioni**: «Filtra chi risponde al mio CQ anche senza Auto» applica i filtri di Attivita' di banda anche al CQ fatto a mano.
- **Finestra RX**: bandierina e paese spostati a destra, la riga Tx non si taglia piu'.
- **Statistiche**: l'interruttore si chiama «Invia statistiche» (acceso di fabbrica) e dice cosa si manda. Con il nominativo impostato, il segnale giornaliero aggiunge un codice ricavato dal nominativo sul PC (SHA-256, il nominativo non si manda mai) per contare le persone e non i PC; il servizio lo salva solo dopo un HMAC con una chiave segreta.
## 0.11.213 - 2026-11-09
- **Aggiornamento dal tray**: con «Aggiorna ora» del tray la finestra di Aurora non mostra la locandina (c'e' gia' la cartolina del tray), anche se Aurora viene aperta per l'occasione.
- **Auto**: colorato solo quando e' acceso (arancio in prova a vuoto, verde in modo reale); spento e' come gli altri pulsanti.
- **Automazioni, continenti**: nuova casella «Escludi»: spuntata, Aurora non risponde ai continenti scelti; spenta, risponde solo a quelli (prima era solo «solo questi», e chi spuntava EU per escluderla otteneva il contrario).
- **Attivita' di banda**: con la finestra RX aperta, i messaggi della stazione con cui si sta facendo il QSO restano solo nella finestra RX.
- **Finestra RX**: il suggerimento su «Hz ±50» spiega che mostra solo la propria frequenza, mentre Auto guarda tutta la banda.

## 0.11.212 - 2026-11-09
- **Automatico**: il pulsante accende le Automazioni nel modo scelto nelle Impostazioni (prova a vuoto o reale); prima chiedeva sempre il modo reale senza la conferma dell'avviso, il motore rifiutava e non succedeva nulla. Se non si accendono, un avviso apre le Impostazioni → Automazioni.
- **Auto**: il pulsante si chiama «Auto» ed e' sempre colorato: viola spento, arancio in prova a vuoto, verde in modo reale.

## 0.11.211 - 2026-11-09
- **Pannello RX**: la finestra RX e' un pannello separato sopra il Log, con la sua barra del titolo (come Bande aperte e Comandi); il pulsantino «RX» del Log lo accende e lo spegne.
- **Log**: scheda DXCC sotto il log piu' compatta.

## 0.11.210 - 2026-11-09
- **Aggiornamento**: se l'installatore silenzioso finisce senza riaprire Aurora (successo aggiornando dal tray), lo script che lo ha lanciato la riapre da solo.
- **Filtro e Automazioni**: scegliendo una novita' (nuova griglia, nuova zona…) si accende da sola la sua evidenziazione in Segnalazioni, se era spenta: prima il filtro mostrava solo le proprie trasmissioni (ON7KEC); messaggio chiaro quando nessuna stazione ha le novita' scelte.
- **Nuova griglia**: evidenziazione «nuova griglia» e «griglia su nuova banda» accese di base (prima spente: Automazioni e filtri «Nuova griglia» non trovavano niente); «Griglia su nuova banda» anche tra le risposte delle Automazioni (ON7KEC).
- **Automazioni**: tra «A chi rispondere» anche «Nuova stazione» e «Stazione su nuova banda o modo»; la pausa per stazione puo' essere 0 (nessuna pausa, la richiama subito) (richieste di ON7KEC).
- **Attivita' di banda**: nel «Filtro» anche le eccezioni come GridTracker: Solo CQ, RR73 come CQ, Ha locatore, Non il mio continente (richiesta di ON7KEC).
- **TCI**: niente avviso «audio muto» quando l'audio TCI arriva basso ma c'e' (issue #9); resta solo con zeri veri.
- Impostazioni, scheda del Log: nuovo riquadro «Database di Log4OM» per scegliere (finestra «Apri file» o percorso a mano) o togliere il file di Log4OM 2; si controlla, si ricorda e i QSO già fatti si ricaricano subito.

## 0.11.209 - 2026-11-09
- **Contest**: nuovi regolamenti YBDXPI FT8 Contest, VHF-UHF FT8 Activity Contest (Europa e Nord America, 144/432/1296 MHz a rotazione) e NCCC FT4 Sprint settimanale; il calendario accetta piu' ordinali («primo,secondo,terzo-mercoledi») e i contest settimanali («ogni-giovedi»); punti per paese e continente.
- **Pannello Log**: linguette «Log | Mappa | RX» a destra; il titolo segue la linguetta; con «RX» la finestra RX come in WSJT-X (chi trasmette dove sta la barretta Rx, ±50 Hz, i messaggi diretti a te e le tue trasmissioni); totale «N QSO» accanto al titolo.
- **Aspetto**: nuova scheda delle Impostazioni con tema (scuro, chiaro, automatico), «Alto contrasto» in chiaro e in scuro per una lettura piu' facile, carattere dell'interfaccia e dei dati, dimensione del testo dal 90% al 140%, colore del testo con controllo del contrasto, anteprima immediata e «Ripristina».
- Stazione: il pannello Log ha le linguette «Log | Mappa»; con «Mappa» la Mappa DX compatta compare al posto del log, nello stesso spazio (la scelta si ricorda).
- **Attivita' di banda**: pulsantino «Filtro» nella barra con le pillole delle novita' (nuovo DXCC, DXCC su banda, nuova griglia, gia' lavorata...; «Tutte» = nessun filtro), seguito anche dalle Automazioni; nella scheda Filtri una sezione completa con novita', SNR minimo, distanza minima e massima, bande, messaggi a me e mie trasmissioni.
- **Automazioni**: in modo reale «Abilita Tx» resta acceso a fine QSO (se il motore lo spegne lo riaccendono; STOP le ferma come prima) e il motore non risponde piu' a chi ci chiama ed e' escluso da continenti, paesi o nominativi delle regole o nascosto dai filtri di Attivita' di banda; lo scarto resta nel registro delle decisioni.
- **Automazioni**: pulsante «Automatico» nella barra in alto per accenderle o spegnerle con un clic (verde in modo reale, arancio in prova; richiesta di ON7KEC).

## 0.11.208 - 2026-11-09
- **TCI**: niente piu' avviso «segnale debole: alza il volume di registrazione» con l'audio dal TCI (non c'e' un volume di Windows da alzare e il segnale si decodifica); restano gli avvisi di ingresso muto e saturo.
- **Contest**: linguette «Allenamento» (pile-up finto leggero, medio o fitto per 15, 30 o 60 minuti con lo scambio del contest scelto, errori, doppi e chi non riceve RR73: niente trasmissione e niente log, punteggio a parte) e «Analisi» (dal log del contest: QSO, moltiplicatori, punteggio, QSO incerti, QSO ora per ora, per banda rate migliore e tempo perso, un consiglio).
- **Contest**: consiglio di banda e modo (per ogni banda del regolamento rate stimato e moltiplicatori nuovi in ascolto, FT4 quando il pile-up e' fitto, pulsante «Porta la radio su …» con le frequenze del regolamento, cambi di banda nell'ora se limitati) e mappa dei moltiplicatori della banda (gia' lavorati, nuovi in ascolto in arancio, sentiti non nuovi; per sezioni, stati e paesi l'elenco dei nuovi): un clic chiama la stazione.
- **Contest**: avviso quando un nominativo composto (tuo o del DX) non permette i messaggi di contest; PACCdigi con 3 punti per le stazioni olandesi (nuovo tipo di punti «per paese»).
- **Contest**: con il contest acceso, su una banda o in un modo non ammessi dal regolamento la trasmissione non parte (Abilita Tx si spegne, con un avviso); il menu delle frequenze mostra solo le bande del contest; lo scambio ricevuto si controlla con le liste di sezioni ARRL/RAC, stati, province canadesi e olandesi (fuori lista: segnato nel log con il motivo e niente moltiplicatore); moltiplicatori DXCC; EDI con righe ERROR per i seriali persi, PSect e antenna (SAnte).
- **Regione IARU**: al primo avvio, se e' ancora «Tutte», si imposta da sola dal nominativo (IU3WJQ -> Regione 1); nelle Impostazioni ogni regione dice a cosa corrisponde (1 Europa, Africa, Medio Oriente, Russia; 2 Americhe; 3 Asia e Oceania).
- **OmniRig**: scelta della radio Rig 1 o Rig 2 nella scheda Radio e con il blocchetto «RIG 1 / RIG 2» a sinistra del display, nei colori dello stile del display (frequenza e PTT; richiesta di IK1SOW).
- **Meno lavoro inutile**: le riletture del log che arrivano insieme si uniscono (dopo un QSO se ne facevano quattro, ognuna con decine di migliaia di QSO); niente confronto con JTDX quando JTDX non c'e' (una riga e una scrittura ogni periodo); registrazioni WAV di ogni periodo spente di base (circa 144 MB e una scrittura ogni 15 s, si riaccendono con AURORA_NATIVE_RECORD=1).
- **Contest e Fox**: interruttore verde «acceso / spento» ben visibile; a contest spento i QSO non vanno nel log del contest e il servizio non lavora sulle decodifiche.
- **Impostazioni**: scheda «CQ e novità» tutta sua (prima era dentro Filtri); scheda Frequenze con i comandi in alto, tabella alta quanto la finestra e righe fitte.
- **Novità**: le etichette «su nuova banda» si chiamano «su nuova banda o modo» (valgono anche per modo con «per modo» in Segnalazioni).
- **Esporta log**: «Salva Cabrillo…» accanto a «Salva ADIF…» (Cabrillo 3.0 con frequenza, data, ora, rapporto e locatore inviati e ricevuti).
- **Q65**: deriva di frequenza (max_drift di W3SZ), ritardo EME fino a 5,5 s nel sincronismo e lista dei messaggi dei contest (q65_set_list2), con i pulsanti «EME», «Deriva» e «Cont» accanto a «Lor/Gau».
- **Automazioni**: filtri di caccia a pulsanti a pillola riquadri «Prossime stazioni» (i CQ interessanti non scelti, dal migliore) e «Ultime stazioni chiamate in automatico» (idee di ON7KEC, issue #6).

## 0.11.207 - 2026-11-09
- **Distanze**: i km sempre interi, senza decimali (nella pagina Contest comparivano con dieci cifre dopo la virgola).

- **Testata**: con la versione nuova pronta la striscia diventa una pillola verde fluo «Nuova 0.11.x» con il puntino che pulsa e «Installa».

## 0.11.206 - 2026-11-09
- **Aggiornamento**: all'avvio, prima dell'installazione e nell'aggiornamento dall'app si chiude anche il core avviato da solo (`aurora.exe`) rimasto acceso, che teneva la porta e mostrava la versione vecchia; si chiude anche l'Aurora che non e' piu' in ascolto ma tiene connessioni aperte con la finestra.
- **Testata**: i pulsanti della striscia di aggiornamento restano leggibili al passaggio del mouse.

## 0.11.205 - 2026-11-09
- **Aggiornamento**: all'avvio Aurora chiude un Aurora di un'altra versione rimasto acceso sulla stessa porta (anche solo su 127.0.0.1), che si prendeva la finestra e mostrava la versione vecchia anche dopo l'aggiornamento; la finestra del programma non usa piu' il service worker e toglie quello vecchio.
- **Aggiornamento**: il controllo si ripete ogni ora (prima ogni 3 ore) e parte 1 secondo dopo l'avvio; la locandina compare subito anche mentre la versione nuova si scarica, con il nastrino «Nuova versione» in diagonale; «Piu' tardi» vale fino alla prossima apertura.
- **Aggiornamento silenzioso**: come le app che si aggiornano da sole, a pacchetto pronto e verificato la locandina installa da sola dopo 5 secondi (con «Annulla», mai mentre la radio trasmette), senza la finestra dell'installatore, e Aurora si riapre da sola.
- **Installatore**: grafica nuova con tutti i modi (FT8, FT4, Q65, MSK144, JT65, JT9, JT4), Contest e DXpedition; con una versione piu' vecchia installata la scelta in alto e gia' selezionata e' «Aggiorna (consigliato)».

## 0.11.204 - 2026-11-08
- **Contest**: nuovi regolamenti C.S.M.I. Marconi Speed Contest (25 aprile, FT4/FT8, stazioni IY, log non da inviare), FT8 DX Contest e FT4 DX Contest dell'European FT8 Club; PACCdigi corretto (orari 12:00-11:59, frequenze FT8 1,843-3,577-7,077-14,077-21,077-28,077 MHz e FT4 dal regolamento, scambio rapporto e numero progressivo).
- **Frequenze**: 70,100 MHz alternativa FT8 dei 4 m; le righe nuove (70 cm, 4 m) si aggiungono anche alle tabelle gia' salvate.

## 0.11.203 - 2026-11-08
- **Aggiornamento**: l'installatore parte solo con Aurora e l'agente chiusi (prima «Impossibile chiudere Aurora» a meta' installazione); la locandina non compare da sola durante l'aggiornamento dal tray.
- **FT-991(A) Link**: nessun errore durante il cambio di banda, DATA-USB rimandato a ogni cambio di banda (la radio riprendeva FM).
- **70 cm**: frequenze FT8 432,174 e FT4 432,170 MHz.

## 0.11.202 - 2026-11-08
- **Categoria del contest a pannello**: nella barra solo la sigla (SO-LP, MO, Rover, 2A); il clic apre un pannello come il menu dei contest con le categorie del regolamento e la loro spiegazione, gli operatori (riga OPERATORS; da soli il nominativo della stazione), e potenza, Assisted e classe del Field Day (trasmettitori + lettera A-F) solo dove il regolamento li prevede. Le scelte si salvano per contest e vanno nell'intestazione Cabrillo (CATEGORY-OPERATOR/POWER/ASSISTED/TRANSMITTER/STATION, OPERATORS) ed EDI, e nello scambio del Field Day (2A EMA). Nuovi campi: nominativo in gara, indirizzo ed email (ADDRESS/EMAIL); nome, indirizzo, email e club si scrivono una volta e valgono per tutti i contest. Pagina Contest segnata BETA con un nastro nell'angolo.
- **Cascata nella pagina Contest**: piccola e senza barre, sotto le Decodifiche e larga quanto loro, come nella Fox (filtro, spot del cluster, barre Rx/Tx trascinabili, clic che sposta la Rx, righello con i messaggi); parte da circa 60 px, con una maniglia sopra per regolarla (fino a 420 px), e l'altezza si ricorda. Le colonne di destra restano a tutta altezza e la pagina sta nella finestra senza scorrere.
- **Pagina Contest piu' grafica**: riquadri con lo stile delle schede della Stazione (bordo e barra del titolo colorata); Decodifiche come Attivita' di banda (fasce alterne, bandiere, nominativo a pastiglia, km, valore a pastiglia verde con ★ per la consigliata, novita' come etichette colorate, doppi attenuati, QSO in corso giallo con la barra rossa).
- **Date del contest nella barra**: accanto alla tendina, compatte («29–30 ago 2026»), calcolate ogni anno dalla regola del calendario; un clic apre gli orari UTC e locali, la durata, ore massime e pausa minima e il link al regolamento; «?» se vanno ricontrollate sul regolamento dell'anno. Al posto della tendina del sistema un menu a comparsa nello stile dell'app: contest raggruppati (HF, Field Day, VHF e oltre, Altro), nome senza anno, data della prossima edizione e pallino di stato (verde in corso, arancio entro 7 giorni, grigio lontano), voce scelta in viola, frecce, Invio ed Esc; il pulsante mostra nome e data, e «ⓘ» accanto apre orari, durata e regolamento.
- **Tx/Rx Split nel QSO in corso del Contest**: lo stesso pulsante della Stazione e della Fox.
- **Pagina Contest** (nuova voce «Contest» nel menu, `#/contest`), come il prototipo approvato: barra del punteggio (contest scelto, tempo alla fine, QSO, moltiplicatori, punti, rate 10 e 60 minuti, previsto a fine gara, scambio inviato, categoria, Fox/Hound bloccato), decodifiche ordinate per valore (punti e moltiplicatori nuovi, doppi barrati, QSO in corso, chi non fa il contest), QSO in corso con la sequenza e «chi chiamare dopo», moltiplicatori mancanti per banda, log del contest con le correzioni a mano e i QSO incerti, consigli e ritmo; finestre Regole del contest (regolamento in breve e link a quello ufficiale), Calendario con «Preparami», Cabrillo/EDI/ADIF con il controllo prima dell'invio, Impostazioni del contest. Testi nelle sei lingue, scheda «Contest» nella Guida.
- **Regolamenti di 17 contest** in file TOML (`core/crates/contest/regole`, sostituibili o aggiungibili nella cartella dei dati `contest/regole`): WW Digi, ARRL Digi, ARRL Field Day, International FT Challenge, ARRL VHF di gennaio, giugno e settembre, CQ WW VHF digitale, IARU R1 MGM 50 e 70 MHz, EU VHF, ARI FT8 Activity 144 e 432, DARC FT4, RSGB FT4, PACCdigi e «Personalizzato», con scambio, bande e frequenze, doppi, punti, moltiplicatori, orari, categorie e formato del log; i valori da ricontrollare sono segnati «da verificare sul regolamento dell'anno».
- **Impostazioni preparate per ogni contest**: scegliendo il contest Aurora imposta messaggi e parola del CQ, scambio (locatore, classe e sezione del Field Day, seriale con il numero di partenza), Fox e Hound spenti, AutoSeq, Hold Tx Freq, chiusura e modo; tutto modificabile e salvato per contest, e «Fine gara» rimette le impostazioni di prima.
- **Sequenza di contest nel motore** come la «Special operating activity» di WSJT-X 3.0.1 (NA VHF, ARRL Digi, WW Digi, EU VHF con i due nominativi tra parentesi, Field Day, RTTY Roundup): scambio ricevuto letto e messo a log, seriale che avanza a ogni QSO, RR73 rimandato se il corrispondente ripete lo scambio. Solo con un contest attivo: fuori dal contest i QSO restano quelli di sempre (e un QSO normale senza rapporto continua a non andare a log). Con un contest attivo Fox e Hound restano spenti e la pagina Fox lo spiega.
- **Log del contest** separato (oltre al log normale, dove ogni QSO va come sempre con gli scambi): doppi per banda o per banda e modo secondo il regolamento, punti (fissi, per banda, per distanza, km IARU), moltiplicatori (campi, quadrati, prefissi WPX, province), punteggio, QSO incerti; esportazione Cabrillo 3.0, EDI (REG1TEST) per banda e ADIF con `CONTEST_ID`.
- **Aggiornamento dall'app anche su macOS**: a ogni release il workflow macOS allega accanto al .dmg il pacchetto di aggiornamento `Aurora-macOS.app.tar.gz` (Aurora.app compressa) con la sua firma minisign `.sig`, fatta con la stessa chiave degli aggiornamenti di Windows. Sul Mac Aurora lo scarica in anticipo con le stesse ripetizioni, ne controlla la firma e con «Installa e riavvia» estrae l'app in una cartella temporanea, sostituisce l'Aurora.app in uso, toglie la quarantena e si riapre (`open -n`) appena la vecchia istanza e' chiusa; barretta in testata e locandina funzionano come su Windows. Se l'app gira dal .dmg, da una copia protetta di macOS (App Translocation) o in una cartella senza permesso di scrittura, l'errore lo dice con il link alla release. Al primo avvio dopo l'aggiornamento macOS potrebbe chiedere conferma (Aurora non e' firmata da Apple). Windows e Linux non cambiano.
- **Automazioni, «Abilita Tx» automatico**: quando le Automazioni si accendono in modo reale Aurora accende da sola «Abilita Tx» (senza, le risposte automatiche non partivano) e lo riaccende prima di ogni risposta o CQ automatico se il motore lo ha spento a fine QSO; quando le Automazioni si fermano (a mano, per un tetto, dal dead-man, con STOP o passando alla prova a vuoto) «Abilita Tx» torna com'era prima: se l'avevano acceso loro, si spegne. In prova a vuoto non si tocca. Il registro delle decisioni lo dice; tooltip e Guida aggiornati (richiesta di ON7KEC, issue #6).
- **Automazioni, interruttore «Prova a vuoto | Modo reale»**: nella testata della scheda Automazioni il modo si sceglie da un piccolo interruttore. Passare al modo reale (solo dal PC) chiede di confermare un avviso nelle sei lingue: Aurora trasmettera' da sola, l'operatore resta responsabile, STOP TX e i limiti restano attivi, ARRL e DXCC non accettano QSO completamente automatici; solo con la conferma parte la richiesta con `accept_license_notice`. Tornare alla prova a vuoto non chiede conferma. Guida e tooltip aggiornati.
- **Automazioni e filtri di Attivita' di banda**: una stazione nascosta dai filtri di Attivita' di banda (continenti, proprio continente, paesi, nominativi, «mostra solo», solo CQ, non standard, gia' collegati; «sempre visibili» e «Bypass» compresi, come nell'elenco) non riceve mai una risposta automatica, anche in prova a vuoto; il registro scrive «nascosta dai filtri di Attivita' di banda». La pagina manda i filtri ad Aurora quando cambiano e all'avvio (`PUT /api/v1/band-filters`, letti con `GET`); al riavvio Aurora li rilegge dalle preferenze dell'interfaccia salvate (richiesta di ON7KEC, issue #6).
- **Rilascio**: pagina Contest in beta (filigrana BETA), automazioni con Modo reale, Mac con Hamlib incluso e aggiornamento dall'app.

## 0.11.201 - 2026-11-08
- **TCI come WSJT-X**: scelta del ricevitore della SDR nella scheda Radio («Ricevitore» RX1 o RX2, come «TCI Client RX1/RX2» di WSJT-X): frequenza, modo, PTT, split, misuratori e audio usano quello scelto; RX2 si accende con `rx_enable` se e' spento (collegamento pronto solo dopo la conferma) e si rispegne alla chiusura. Ogni comando di scrittura (frequenza, modo, PTT, VFO B e split, potenza, accordo) aspetta l'eco del server con i tempi di WSJT-X (frequenza 2 s, modo/PTT/VFO B 1 s, split 0,5 s), viene ripetuto una volta e poi da' un errore chiaro; una frequenza confermata a oltre 1 MHz da quella chiesta e' un errore; la frequenza e il modo gia' giusti non si rimandano e il modo voluto si rimette se la SDR lo cambia. Alla chiusura lo split acceso da Aurora si toglie prima di «Spegni».
- **TCI, audio a frequenze diverse da 48 kHz**: se il server chiede l'audio da trasmettere a 24, 12 o 8 kHz (`audio_samplerate`) l'onda viene ricampionata (filtro sinc a finestra, continuo tra un chrono e l'altro) e il tono resta dov'e'; in ricezione la cascata e il decodificatore accettano gia' ogni frequenza da 8 kHz in su.
- **TCI, PWR − / + e TUNE**: i pulsanti PWR del display (a passi del 5%) cambiano la potenza della SDR (`drive`) e TUNE accende e spegne la portante di accordo (`tune`); potenza e accordo si leggono dalla SDR. Guida «SDR con TCI» aggiornata.
- **Automazioni riordinate** (Impostazioni → Automazioni): testata sempre visibile con stato Accesa/Spenta, Prova a vuoto/Modo reale, risposte e QSO fatti del giorno, ultima azione e il pulsante Accendi/Spegni; sotto cinque blocchi a griglia (A chi rispondere, Chi scegliere prima, Limiti di sicurezza, Esclusioni, Quando non c'e' nessuno), ognuno con il suo «?» e un suggerimento su ogni comando; registro delle decisioni compatto e colorato (verde risposte e CQ, arancio saltati con il motivo, rosso bloccati).
- **Regole nuove nel motore delle automazioni**, salvate con le altre in `automation-rules.json` e valide anche in prova a vuoto (il registro dice cosa avrebbe fatto): «nuovo modo» (paese mai collegato nel modo in uso, lo stesso calcolo della scheda DXCC); al massimo N QSO all'ora (0 = nessun limite; contano i QSO registrati con stazioni chiamate dall'automazione o arrivate al suo CQ); attiva solo in una fascia oraria in ora locale (anche oltre la mezzanotte; il registro dice quando esce e quando rientra); paesi esclusi scelti dall'elenco DXCC (`GET /api/v1/automation/countries`); solo certi continenti; CQ da solo dopo N minuti senza CQ a cui rispondere, solo in modo reale, a trasmissione ferma e dentro la fascia: ogni CQ conta come una risposta di fila senza QSO, e se l'automazione si spegne (tetto, dead-man, operatore) con un suo CQ in onda la trasmissione si ferma. Di base tutto spento e nessun limite orario; STOP, dead-man e tetti restano. Interruttore del Band Hopping e collegamento alla scheda Sequenza per l'elenco delle bande. Guida aggiornata.
- **Modo**: il pulsante del modo si blocca solo mentre la radio trasmette, non con Abilita Tx acceso in ricezione.
- **Barra del periodo**: scorre continua invece che a scatti.

## 0.11.200 - 2026-11-08
- **Aggiornamento scaricato in anticipo**: quando il controllo trova una versione nuova, sul PC Aurora la scarica subito in sottofondo (con le ripetizioni gia' esistenti) e ne controlla la firma, senza installarla; il pacchetto resta pronto e «Installa» non lo riscarica (ne ricontrolla solo la firma sul file). L'installatore parte solo con il file completo e la firma valida; se lo scaricamento non riesce lo stato lo dice e si puo' riprovare. `GET /api/v1/update` ha il nuovo `stage` (fase, percentuale, MB, velocita', secondi mancanti, errore) e c'e' `POST /api/v1/update/download` per riprovare.
- **Barretta dell'aggiornamento nella testata**: durante lo scaricamento, al posto dell'icona, una barretta arancio compatta con «⬇ versione», la barra e «45% · 6 s»; a fine scaricamento diventa «Pronto · Installa e riavvia», in errore «Download non riuscito · Riprova». Un clic sulla versione apre il pannello di sempre (note, Piu' tardi).
- **Cartolina del tray con l'avanzamento**: «Aggiorna ora» non chiude piu' la cartolina, che mostra la barra con percentuale, MB scaricati e totali, velocita' e tempo che manca, e i passi Scarico → Controllo → Installo → Riavvio (quello in corso evidenziato, quelli fatti con ✓); se il pacchetto era gia' pronto salta a Installo. In errore mostra il motivo e «Riprova».
- **Documentazione**: memory con le decisioni del 2026-11-08; informativa privacy con il download anticipato degli aggiornamenti.

## 0.11.199 - 2026-11-08
- **Nuovo sistema di controllo «FT-991(A) Link (UDP)»** (Impostazioni → Radio, accanto a Hamlib, OmniRig e TCI) per le Yaesu FT-991/FT-991A collegate al programma FT-991(A) Link, che tiene la porta COM: Aurora manda i comandi CAT Yaesu via UDP (indirizzo di base 127.0.0.1:50001, modificabile), un comando per datagramma con risposta attesa 500 ms e una ripetizione. Legge frequenza (`FA`), modo (`MD0`) e PTT (`TX`) a intervalli, cambia frequenza e modo (DATA-USB per FT8), trasmette con il PTT via CAT (`TX1;`/`TX0;`), legge lo S-meter (`SM0;`) se il programma lo da' e lo ignora se no, «Accendi» e «Spegni» con `PS1;`/`PS0;`, si ricollega da solo. Solo VFO A: lo split e' sempre simulato (la frequenza si sposta solo in trasmissione). Se il programma non risponde lo stato dice di aprire COM Port e premere Start UDP in FT991Link; nuova scheda nella Guida.

- **Spot del DX Cluster sulla cascata** rifatti: etichette piccole e compatte (nominativo in carattere monospazio, sfondo scuro semitrasparente, bordo sottile giallo) nella parte alta della cascata, sotto le etichette Rx/Tx, e non piu' sopra lo spettro o il righello delle frequenze. Gli spot vicini si dispongono su al massimo tre righe senza sovrapporsi; quelli che non trovano posto finiscono in un «+N» che li elenca nel suggerimento. Una tacca sottile segna la frequenza esatta, il clic porta la ricezione li' come prima e il suggerimento mostra anche il commento dello spot.

- **Pagina Fox compatta**: la testata sta in due righe basse (nome e stato, i numeri della sessione in tesserine piccole, Posti, CQ verso, UltraFOX, Piu' CQ, Coda automatica e Azzera; sotto Fox, Tx, STOP, i comandi di ricezione, lo split e la verifica OTP), con gli stessi comandi di prima. Intestazioni dei riquadri e righe piu' basse e dense; la pagina riempie la finestra senza scorrere e lo spazio liberato va a «Chi chiama», ora il riquadro piu' grande (su 1880x950 circa 24 righe visibili invece di 8-9), con sotto la cascata, larga solo quanto lui. In mezzo QSO in corso, In onda, In coda e Fox log scendono fino in fondo alla pagina e si dividono l'altezza in parti uguali; «Messaggi ricevuti» resta a destra a tutta altezza. Le due maniglie regolano l'altezza della cascata.
- **KG4**: Guantanamo solo con il suffisso di due lettere; KG4ABC e simili sono Stati Uniti.
- **Trasmissione**: il CQ (Tx6) scritto a mano si salva in `tx6-cq.txt` e torna al riavvio; barra del periodo arancio e rossa in Tx.
- **Avvio lento della finestra** (WebView2 dopo un aggiornamento) non piu' segnalato come blocco del programma.
- **README**: tolte etichetta e sezione SignPath (domanda non accolta per ora).

## 0.11.198 - 2026-11-08
- **Attivita' di banda** si svuota sempre al cambio di frequenza della radio (almeno 1 kHz).
- **Impostazioni**: scegliendo un display la finestra non scorre piu' fuori schermo (restava solo lo sfondo sfocato).
- **Display quasi quadrati nella Stazione** (Yaesu ambra, Icom blu, Icom nero): la riga con modo, menu delle frequenze e Monitora/Hound/SWL non sparisce piu', resta a sinistra del display, e i pannelli partono sotto il display invece di salire sotto la testata (anche con «Dimensione del testo» ingrandita). Nella scelta del display (Impostazioni → Radio) il clic su un quasi quadrato non fa piu' scorrere via la finestra delle Impostazioni lasciando solo lo sfondo sfocato.
- **Impostazioni → Radio, «Apri Audio»** nel riquadro delle impostazioni consigliate ora porta davvero alla scheda Audio della stessa finestra (nel riquadro e nella finestra a parte); anche un nuovo indirizzo `#/impostazioni/<scheda>` con le Impostazioni gia' aperte cambia scheda.
- **Bandiere nelle liste**: tolta la cornice chiara che disegnava un rettangolo attorno alla bandiera; in Attivita' di banda e nel DX Cluster le bandiere sono circa il 22% piu' grandi, con il riquadro nelle proporzioni della bandiera e le righe allineate come prima.
- **Pagina Fox: una sola barra di comandi in alto**: sotto titolo, stato e contatori, Accendi Fox, Abilita Tx e STOP TX stanno nella stessa barra dei comandi di ricezione (Monitora, Hound, SWL, AGC, Filtro, Ferma, Decodifica, Cancella...) e dello Split, che prima erano sotto la voce «Cascata»; tutti i pulsanti hanno le stesse misure e lo stesso stile. Sulla cascata resta solo la sua barra degli strumenti.
- **Schermata di avvio aggiornata**: sotto il motto le sigle dei modi oggi supportati (FT8, FT4, JT65, JT9, Q65, MSK144) in pastiglie uguali; versione presa dal core o, se non risponde ancora, da quella dell'interfaccia (mai scritta a mano); righe centrate con una sola spaziatura fra gli elementi.
- **Scheda SDR nelle Impostazioni** (accanto a Radio e Audio): in un posto solo l'indirizzo del server TCI (lo stesso del CAT), lo stato del collegamento con la frequenza, l'audio in uso e il pulsante «Usa il TCI per tutto» che, dopo una conferma, mette il CAT su TCI e l'audio su «TCI (dalla radio)»/«TCI (alla radio)»; l'interruttore «Pagina QMAP nel menu» (spostato qui da Generali, spento di base) con la sorgente I/Q di QMAP e il pulsante per aprirla; le radio adatte e i collegamenti alle sezioni TCI e QMAP della Guida (`#/guida/<sezione>`). Dalla finestra a parte delle Impostazioni le pagine si aprono nella finestra principale, e le preferenze cambiate li' valgono subito anche nella finestra principale.
- **QMAP come WSJT-X 3**: nel minuto di 60 s cerca anche i Q65-30 nelle due meta' («+30 s»), decodifica gia' a 19,5, 30 e 49,5 s oltre che a fine minuto, salta le meta' in cui si trasmette; sincronismo controllato per ogni candidato prima del decodificatore e ritardo dell'eco lunare fino a 5,5 s; media dei periodi per ogni segnale («Media», con il pulsantino per cancellarla, ×N sui messaggi dalla media); Luna (Az/El) e Doppler della propria eco dal locatore delle impostazioni, con la frequenza «sked» di ogni messaggio.

- **Hound con SuperFox: verifica OTP** come WSJT-X: la riga `$VERIFY$ CALL 123456` che accompagna ogni pacchetto SuperFox/UltraFOX si nasconde (o si mostra con «Mostra i messaggi OTP») e il codice va alla stessa verifica in linea del Fox classico, con l'esito «CALL verified/invalid» a 750 Hz; la riga non va ai programmi collegati via UDP.
- **Etichetta Hound**: accanto a RX/TX una piccola etichetta «Hound» (o «Super Hound» quando si riceve un SuperFox), rossa finche' il Fox non e' verificato e verde dopo la verifica OTP, come in WSJT-X.
- **Fox: seme OTP salvato nel programma** (`fox-otp.json` nella cartella dei dati, tolto dal pacchetto per l'assistenza): torna da solo a ogni avvio, non solo quando si apre la pagina Fox; la pagina non lo rilegge (casella vuota = resta quello salvato, «Togli» lo cancella). Un seme rimasto nel browser passa al programma una volta.
- **Fox log su Club Log**: pulsante «Club Log» nel Fox log che mette i QSO della sessione nella coda dell'invio diretto a Club Log (serve Club Log acceso nelle impostazioni; i doppioni Club Log li tiene buoni).
- **Fox: QSO per continente** nei numeri della pagina Fox.
- **Q65 piu' sensibile e piu' veloce**: la decodifica di un periodo segue ora `q65_decode.f90` di WSJT-X (sincronismo a 1/8 di simbolo, soglia statistica dei candidati, frequenza di ricezione provata sempre, ricerca fine su mezzi bin e sedicesimi di simbolo, equalizzazione della banda) e, con il DX noto, prova la lista dei messaggi del QSO come la decodifica «q3». Su segnali di prova decodifica come `jt9` o meglio (fino a 1 dB in piu' senza Doppler) e costa 0,04-0,9 s per periodo invece di alcuni secondi (`docs/q65-confronto.md`).
- **Correzione urgente**: decodifica anticipata FT8 spenta; nella 0.11.197 un R+rapporto letto a 11,8 s si perdeva nella sequenza e si ripeteva il rapporto invece di RR73.
- **QSO senza rapporto** dell'altra stazione: non va piu' a log; «R + locatore» cliccato fa ripetere il nostro rapporto.
- **Cambio di banda**: il menu delle frequenze si riattiva quando la radio si collega dopo l'apertura; il nome della banda porta sulla frequenza principale.

## 0.11.197 - 2026-11-08
- **Fox (DXpedition)**: verifica OTP come WSJT-X (codice a 6 cifre dal seme di 16 caratteri: `CALL.123456` nel Fox classico, nel pacchetto con UltraFOX); niente trasmissione Fox sulle frequenze FT8 standard e nella sottobanda WSPR; ordinamento dei Hound da un programma esterno via UDP (AnnotationInfo); pagina Fox con ritmo dei QSO, doppio ordinamento e filtri dei chiamanti, distanza, prossimo pacchetto, parametri e Fox log salvabile in ADIF e Cabrillo.
- **Avvio**: appena la radio risponde (controllo ogni 0,3 s) va sull'ultima banda scelta, sulla frequenza principale del modo in uso; la banda si ricorda in `ultima-banda.txt`.
- **Q65: modello di evanescenza e «Cancella media»**: accanto a periodo e sottomodo di Q65 una tendina Lor/Gau (modello lorentziano come WSJT-X, o gaussiano) e un pulsantino che svuota la media dei periodi; la scelta resta dopo il riavvio.
- **Q65: confronto con WSJT-X** su segnali di prova in `docs/q65-confronto.md`.
- **Decodifica anticipata FT8** (come `m_earlyDecode` di WSJT-X): a 11,81 s una decodifica veloce del periodo non ancora finito mostra subito le stazioni forti; a fine periodo la decodifica intera aggiunge solo i messaggi nuovi.
- **Accendi/Spegni la radio**: 15 s di attesa per l'accensione (Hamlib aspetta la radio) e alla chiusura Aurora aspetta il core, cosi' lo spegnimento fa in tempo.
- **DX Cluster e Log**: colonne compatte, titoli in linea con i dati, paese separato.
- **TCI** (SunSDR/ExpertSDR, ANAN con Thetis): nuovo sistema di controllo nella scheda Radio con l'indirizzo del server (di base `127.0.0.1:40001`); frequenza, modo USB/USB dati e PTT via rete, ricollegamento automatico. Anche l'audio passa dal TCI, senza cavi audio virtuali: nella scheda Audio l'ingresso «TCI (dalla radio)» porta l'audio ricevuto a cascata, livello e decodificatore, l'uscita «TCI (alla radio)» manda l'onda alla SDR a ogni richiesta del server. S-meter, potenza e ROS dalla SDR; split vero sul VFO 1 o simulato; «Accendi» e «Spegni» accendono e spengono la SDR (`start;`/`stop;`).
- **Q65 completo**: periodi da 15, 30, 60, 120 e 300 s e sottomodi da A a E, scelti con due tendine accanto al selettore dei modi («Q65-60B») e ricordati alla riapertura; durata dei periodi e trasmissione seguono la scelta. Ricezione come WSJT-X: ipotesi AP del QSO (CQ, mio nominativo, nominativo del DX, RRR/73/RR73), metrica dell'evanescenza rapida per EME e scatter (tabelle lorentziane e gaussiane), media dei periodi della stessa parita' per i segnali troppo deboli per un periodo solo.
- **QMAP** (ricezione panoramica Q65 come WSJT-X 3): nuova pagina che decodifica tutta una fetta fino a 90 kHz da un SDR (flusso I/Q via TCI o file WAV I/Q), mostra lo spettro con i segnali trovati e con «QSO» porta la radio sul segnale in Q65 con periodo e sottomodo giusti. Da provare dal vivo con un SDR.
- **Installatore**: pagina «Dati che Aurora manda in rete» con i servizi e dove si spengono; firma gratuita con SignPath preparata (`.github/workflows/windows.yml`, `docs/signpath.md`), da attivare.
- **UltraFOX**: il codice polare si chiama AQP-127 (`docs/aqp-127.md`); le posizioni del messaggio si ricalcolano con `examples/tabelle_qpc.rs`.
- **Accendi e Spegni la radio** (come JTDX, `RigPower`/`RigPower_off`): due caselle nella scheda Radio con Hamlib; `\set_powerstat 1` al primo collegamento, `\set_powerstat 0` alla chiusura di Aurora.
- **Band Hopping con MSK144** («MSK144 6m»).
- **Agente nel tray**: «Cerca aggiornamenti» risponde sempre, anche quando GitHub non risponde (prima nessuna finestra).
- **Misura della decodifica FT8** su periodi veri (`ft8/examples/misura_wav.rs`): banda piena, profondita' 3, 1,7-2,8 s.
- **Installa e riavvia**: barra di download come quella di un browser (percentuale, MB, velocita' e tempo che manca); il motore dice l'avanzamento in `GET /api/v1/update` (`download`).
- **Pannello Log stretto**: le colonne non escono piu' dal riquadro (sotto 380 px si toglie Paese, sotto 300 px anche Modo e Rapporti).
- **Elementi nascosti o staccati**: le finestre vicine si allargano da sole a riempire il posto lasciato libero (`fillGaps`), poi si possono ritoccare.
- **Impostazioni**: Dati della stazione su tre colonne allineate con la dimensione del testo a segmenti; Finestre con una tessera per elemento e il pallino del posto.

## 0.11.196 - 2026-11-08
- **Maniglie per allargare le finestre**: una sola per ogni confine, che allarga e stringe insieme le finestre delle due parti (per esempio DX Cluster con Bande aperte e Comandi); c'e' solo dove allargando nessuna finestra finisce sotto un'altra.
- **AutoSeq**: suggerimento che spiega cosa fa acceso e spento (anche la stazione che chiama preparata come prossimo DX, senza trasmettere).
- **README**: macOS nei badge e link diretto al `.dmg`; badge di Tauri.
- **Aggiornamento silenzioso**: dall'app l'aggiornamento si installa senza aprire la finestra dell'installatore e Aurora si riapre da sola.
- **Installatore**: grafica nuova con tutti i modi (FT8, FT4, Q65, MSK144, JT65, JT9, JT4), Contest e DXpedition; con una versione piu' vecchia gia' installata la scelta di base e' l'aggiornamento («Non disinstallare»); la disinstallazione non cancella mai i dati (tolta la casella «Elimina i dati»). Modello NSIS proprio (`desktop/src-tauri/installer/installer.nsi`, da quello di Tauri 2.12.4).
- **Finestre sempre davanti**: aperta dal tray (o da un'altra istanza) la finestra di Aurora, con l'avviso della versione nuova, viene sopra a tutte le altre: l'agente cede il primo piano (`AllowSetForegroundWindow`) e la finestra resta un attimo «sempre in primo piano».
- **Righe colorate leggibili al passaggio del mouse** (QSO in corso in giallo, mio nominativo in giallo o ciano).
- **CQ e novita'**: paese e ora dell'ultima ricezione nelle caselle, DXCC nuovo che lampeggia; avviso in evidenza del DXCC nuovo con suono proprio («Allarme DX raro»), regolabile in Notifiche.

## 0.11.195 - 2026-11-08
- **LogHX**: tipo pronto in Programmi collegati (flusso WSJT-X sulla 2237 con Logged ADIF) e voce della Guida rifatta dal registro delle versioni di LogHX 3.1: impostazione di JTDX in LogHX, «Active calls» con «Accetta richieste UDP», multicast o rebroadcast con GridTracker, CAT condiviso con OmniRig.
- **Band Hopping**: tasto destro sul selettore delle frequenze (era sui pulsanti delle bande, tolti).
- **Stazione**: interruttori di ricezione in una barra a segmenti (acceso = verde), modo, frequenza e interruttori su una riga.
- **Scaricamento dell'aggiornamento piu' robusto**: con un errore del server di GitHub (5xx, 429) o la rete che cade si riprova tre giri, alternando l'indirizzo pubblico e l'API di GitHub (un utente aveva solo «504» sull'indirizzo pubblico).
- **macOS**: `.dmg` universale compilato da GitHub a ogni release (non firmato da Apple).
- **Aggiornamento non riuscito**: la pagina dice il motivo (scaricamento, salvataggio, firma, avvio dell'installatore) invece del solo `install_failed`, e l'errore arriva anche nei rapporti.
- **Q65-30A** nel motore proprio: ricezione e trasmissione (`jt::q65`: codice QRA 15,65 su GF(64) con passaggio di messaggi, CRC-12, messaggi a 77 bit come FT8), selettore dei modi, frequenze di WSJT-X (6 m 50,275 e 2 m 144,180 MHz; 50,211 e 144,116 EME come alternative). Il decodificatore supporta anche i periodi 15-300 s e i sottomodi A-E, non ancora selezionabili.

## 0.11.194 - 2026-11-08
- **Corretto**: con la radio collegata, un cambio banda che la radio non confermava in tempo scriveva la frequenza «a mano» e la radio rimbalzava fra due bande (difetto della 0.11.193).
- **JT4** (sottomodo A) nel motore proprio: ricezione, trasmissione e selettore dei modi (`jt::jt4`, Fano con la metrica di `getmet4`).
- **Frequenze**: tendina con tutte le frequenze del modo in uso, banda per banda, come in WSJT-X (standard, alternative, DXpedition); aggiunte FT4 e JT9 a 60 m e 28,091 MHz FT8 dalla tabella di WSJT-X.
- **Display della radio**: i tasti non diventano grigi al passaggio del mouse.

## 0.11.193 - 2026-11-07
- **Radio senza CAT**: nuovo sistema di controllo «Nessuno» in Impostazioni > Radio. Corretto: con il motore proprio i pulsanti delle bande non cambiavano mai la frequenza senza radio (il `Rig` del motore nascondeva la frequenza a mano, `AppState::dial_rig`); se la radio scelta non risponde le bande cambiano comunque la frequenza di Aurora.
- **Radio**: «Applica» sempre attivo.
- **Log**: in «Aggiungi QSO» il modo si sceglie da una tendina completa (digitali, fonia, CW, altri); il pulsante «+ Aggiungi QSO» sta accanto al titolo.

## 0.11.192 - 2026-11-07
- **Impostazioni**: «Salva» sempre attivo; senza modifiche in sospeso dice «Tutto salvato» (molte voci si salvano da sole appena cambiate, e il pulsante spento sembrava guasto).

## 0.11.191 - 2026-11-07
- **Bande senza CAT**: senza radio comandabile i pulsanti delle bande (e il doppio clic sugli spot) impostano solo la frequenza di Aurora, ricordata al riavvio (`frequenza-a-mano.txt`, `ManualDialHook`, `manual_dial` in `/api/v1/station-info`); la radio si sposta a mano. Voce nuova della Guida «Senza CAT: la banda a mano».

## 0.11.190 - 2026-11-07
- **Log**: «Aggiungi QSO» (QSO scritto a mano: nominativo, data e ora UTC, banda o frequenza, modo, rapporti, locatore, nome, commento; va a log come gli altri, anche ai programmi collegati, con `Event::QsoLogged`), «Elimina selezionati» e «Svuota il log» con conferma. I QSO cancellati spariscono anche da `aurora_log.adi` (`logbook::adif_without`); svuotando, il file si mette da parte con la data. API `POST` e `DELETE /api/v1/log/qsos`, solo dalla rete di casa.
- **Guida di BBLogger** riscritta dai documenti ufficiali (aribusto.it): interfaccia Wsjtx con Msg ID 5 e 12, «UDP 12» e «Auto-Save», JTAlert sulla 2334; nuova voce per il modo file ADIF con `aurora_log.adi`.

## 0.11.189 - 2026-11-07
- **Dimensione del testo** (issue #3): Impostazioni > Generali, da 90% a 160% per tutta l'interfaccia (`zoom` sulla radice, `lib/uiScale.ts`), anche con Ctrl +, Ctrl - e Ctrl 0; vale per ogni dispositivo a parte (`aurora-ui-scale` tra le preferenze proprie del telefono).
- **Impostazioni** (issue #4): «Salva» salva e lascia aperta la finestra; il pulsante Applica non c'e' piu'; «Chiudi» e la X chiedono se scartare le modifiche non salvate (prima la X le scartava senza avvisare).

## 0.11.188 - 2026-11-07
- **Comandi**: messaggi come toast (niente `live-note` sotto i pulsanti), nessun avviso per frequenze e interruttori; pulsanti `flex: 0 1 auto` che si stringono invece di uscire dal bordo.
- **README**: badge VirusTotal e analisi antivirus degli installatori.

## 0.11.187 - 2026-11-07
- **Comandi**: Tune di nuovo disegnato (`prefs.cmdTune`, rosso mentre trasmette), Spot DX su DXSummit (`postSpotDxsummit`, solo con `AllowSpotsDXSummit`), Log QSO solo con `prefs.cmdLogQso` (prima sempre visibile); sei pulsanti in una riga.
- **Mappa DX**: linea da me al DX con Abilita Tx o in trasmissione; legenda in una riga.
- **Guida**: pannello Comandi descritto com'e' oggi; aiuto DXSummit con il posto giusto del pulsante.

## 0.11.186 - 2026-11-07
- **Schede staccate**: con almeno una scheda della Stazione staccata (o nascosta) la pagina si sblocca: spostamento e ridimensionamento delle altre, misure salvate a parte per insieme di schede staccate (`aurora-board-staccate`); rimesse tutte, torna la disposizione bloccata.
- **Menu per staccare** mai tagliato dalla scheda (`:has(.dock-detach-menu)`).
- **Bande aperte staccata**: nuovo elemento `bands` (prima staccava `dxmap` e apriva la Mappa DX; la Mappa DX staccata toglieva Bande aperte dalla Stazione).

## 0.11.185 - 2026-11-07
- **Coda**: con un DX impostato le chiamate vanno sempre in coda (`QueueReply` non risponde piu' da solo), massimo 4 (`QUEUE_MAX`), colonna accanto al DX.
- **Comandi** in un blocco della disposizione a se' (`cmds`); le disposizioni salvate dividono lo spazio di Bande aperte.
- **Trasmissione**: doppio clic su RX = Canc DX; riga del DX ad altezza fissa.
- **Bande aperte**: colonne Giorno/Notte fisse e allineate, icone sole e luna, fino a 5 stazioni lontane se entrano.
- **Interfaccia**: barre del titolo con l'aurora pastello, DXpedition in cima dopo 15 s, piccole correzioni.

## 0.11.184 - 2026-11-07
- **Chiusura RR73 come WSJT-X**: dopo il nostro RR73 a log, senza novita' dall'altro, Aurora salta il periodo invece di ripeterlo (`hold_slot`); risponde se ripete il R+rapporto, chiude al 73, si ferma dopo 3 periodi.
- **Ripresa del QSO**: doppio clic o Wait and Reply con lo stesso DX ripartono dal messaggio scelto (caso BG2EFX).
- **Wait and Reply / Wait and Call spenti di fabbrica**.
- **Interfaccia**: le 3 piu' lontane con colonne fisse e paese, pie' di pagina piu' leggibile, logo con l'aurora che scorre, scelta della lingua tolta dalla barra in alto.

## 0.11.183 - 2026-11-07
- **Chiusura con RRR come WSJT-X** (verificato sui sorgenti 2.7 e 3.0.1, `message_is_73`): mandare RRR non registra piu'; si registra al suo 73 (`Status::R73`) o, se non arriva, all'ultimo tentativo di chiusura o dopo 5 risposte RRR al suo R+rapporto ripetuto (`RRR_REPEATS`, ora contato anche prima della registrazione). RR73 e 73 invariati.

## 0.11.182 - 2026-11-07
- **Messaggi dell'autore, conteggio**: Aurora e l'agente nel tray dicono al servizio «cartolina mostrata» (`POST /v1/messaggi/<id>/visto`, codice anonimo dell'installazione, solo con il conteggio delle installazioni attive acceso); la pagina dei messaggi mostra «Visto da N · M attive potevano riceverlo» (M dalla tabella `attivi`). Informativa privacy aggiornata.

## 0.11.181 - 2026-11-07
- **QSO a log**: nuovo effetto sulla riga del Log (scelta del proprietario, proposta 2a): aurora viola-magenta-azzurro-verde che scorre in uno strato `.qso-fx` sotto la riga, due scie viola sul bordo, nominativo viola, «A LOG» in fondo; tolti il verde fluo e il giallo.
- **Statistiche**: alla prima apertura le schede (numeri, Per banda, scheda DXCC, paesi mancanti) sono subito al loro posto con «…»; prima la scheda DXCC compariva a sinistra e poi saltava nella sua colonna.

## 0.11.180 - 2026-11-07
- **Messaggi dell'autore, traduzione**: pulsante «Traduci in tutte le lingue» nella pagina dei messaggi; il servizio `aurora-rapporti` traduce dall'italiano con Workers AI (Llama 3.3, istruito sul gergo radioamatoriale) in `POST /v1/messaggi/traduci`, solo con ADMIN_TOKEN e con il freno ai tentativi; le traduzioni si ricontrollano nella cartolina prima di pubblicare.

## 0.11.179 - 2026-11-07
- **Messaggi dell'autore, temi**: cinque cartoline (Natale con il cappellino sull'angolo, Anno nuovo, Pasqua, Aggiornamento, Servizio) in Aurora e nell'agente nel tray (`AURORA_AGENTE_PROVA=natale` per provarle); il tema viaggia nel campo `stile` del servizio `aurora-rapporti` (colonna D1 nuova), le versioni vecchie mostrano la cartolina normale.
- **Pagina dei messaggi**: modulo a sinistra e cartolina d'anteprima sempre visibile a destra con scelta della lingua; i modelli sono gia' scritti in tutte e sei le lingue e si chiamano nella lingua dell'interfaccia; scelta del tema a mano.
- **Pannello Log**: scheda DXCC un po' piu' piccola (nominativo e paese, bandiera, campo Prova, caselle).

## 0.11.178 - 2026-11-07
- **Attivita' di banda**: le mie trasmissioni con lo stesso testo (il CQ ripetuto ogni periodo) restano una riga sola, la piu' recente, con «×N»; quelle diverse del QSO restano tutte (scelta del proprietario: JTDX le mostra tutte).
- **QSO in corso**: oltre alla riga ferma in cima resta in lista l'ultima risposta della stazione ricevuta da me (prima spariva quando l'ultimo messaggio era il mio).

## 0.11.177 - 2026-11-07
- **Audio che perde blocchi**: l'avviso ha «Come risolvere» (anche un clic sul testo) che apre una scheda con i sei controlli da fare sul PC, in 6 lingue, su due colonne sugli schermi larghi.

## 0.11.176 - 2026-11-07
- **Agente, «Aggiorna ora»**: se Aurora non conosce ancora la versione nuova (ultimo controllo di prima della pubblicazione) la chiede subito a GitHub invece di rispondere «nessuna versione nuova trovata».

## 0.11.175 - 2026-11-07
- **Messaggi agli utenti**: modelli pronti, anteprima della cartolina sul PC dell'autore, contatori dei caratteri, conferma prima di pubblicare con destinatari e scadenza, «Usa di nuovo» nell'elenco dei messaggi.
- **Icona dei messaggi**: all'avvio Aurora non riporta piu' alla Stazione chi apre `#/messaggi-autore`.

## 0.11.174 - 2026-11-07
- **Agente: «Aggiorna ora» installa davvero** la versione nuova (prima apriva solo Aurora): chiede ad Aurora di scaricare e installare; con Aurora chiusa la apre e aspetta che risponda.
- **DXpedition sentite**: riga «SENTITA DA TE» con frequenza esatta, modo, segnale e ora dell'ultimo messaggio ricevuto; doppio clic sulla spedizione la chiama come in Attivita' di banda (un clic apre la scheda).

## 0.11.173 - 2026-11-07
- **Filigrana PROVA LOCALE** solo nella prova nel browser, mai nella finestra del programma installato (nemmeno con la grafica di prova).
- **Prova nel browser** (`vite.prova.config.ts` fuori dal repository, icona «Aurora - Prova locale»): prende la configurazione del PC e non la riscrive.

## 0.11.172 - 2026-11-07
- **Finestra dell'aggiornamento**: con le Impostazioni aperte dentro la finestra principale restava nascosta e non cliccabile (la pagina sotto e' disattivata, `inert`, e la locandina stava li' dentro); ora e' fuori dalla pagina, sopra le Impostazioni.
- **Agente nel tray**: la cartolina non si apriva con Aurora aperta (WebView2 rifiutava la finestra: stessa cartella dati con impostazioni diverse, errore 0x8007139F); ora l'agente ha la sua cartella (`%LOCALAPPDATA%\Aurora\agente-webview`) e la pagina della cartolina e' un file temporaneo. Registro dell'agente in `%TEMP%\aurora-agente.log`; `AURORA_AGENTE_PROVA=1` mostra una cartolina di prova all'avvio.
- **Scheda DXCC elastica**: sempre larga quanto il pannello (prima una colonna fissa di 408 px usciva dal riquadro, campo «Prova» compreso).

## 0.11.171 - 2026-11-07
- **Riga Tx con etichetta**: la tua riga di trasmissione in Attivita' di banda porta l'etichetta della stazione chiamata (presa dal suo ultimo messaggio ricevuto).

## 0.11.170 - 2026-11-07
- **Errori della radio**: il messaggio dice il motivo vero mandato dal core (es. «la radio non ha raggiunto la frequenza»); tolto il vecchio «controlla OmniRig» che compariva anche con Hamlib.
- **Potenza**: sopra il 98,5% si mostra 100% (Hamlib legge l'FT-2000 a 100 W come 0,992).
- **Agente**: «Domani parte…» solo per le DXpedition di paesi non ancora lavorati (elenco salvato da Aurora; senza elenco o vecchio di 7 giorni, per tutte).
- **Messaggi agli utenti** (solo per l'autore): pagina di Aurora fuori da ogni menu (`#/messaggi-autore`), aperta da un'icona sul desktop dell'autore, per scrivere, vedere e togliere i messaggi push; il segreto resta solo su quel PC; tolta la pagina web del servizio; il servizio frena i tentativi ripetuti.

## 0.11.169 - 2026-11-07
- **Agente nel tray** (nuovo): Aurora avviata con `--agente` resta accanto all'orologio anche chiusa (icona sempre visibile), apre Aurora con un clic e mostra la cartolina con il suono per le versioni nuove (sempre) e i messaggi dell'autore; a scelta Propagazione (tempesta geomagnetica, 12-10 m aperti), DXpedition che partono domani e riepilogo di ieri. Controlla all'avvio e ogni ora; con Aurora aperta non ripete gli avvisi. Acceso di fabbrica e in avvio con Windows; si spegne dalla pagina «Agente nel tray» delle Impostazioni (o `AURORA_AGENTE=0`). Prima di un aggiornamento Aurora lo chiude.
- **DXpedition in onda**: salgono in cima all'elenco finche' sono spottate (15 minuti), con chi le ha spottate e il modo (dal cluster, dal commento o dalla frequenza); doppio clic sulla frequenza porta la radio li'.
- **Attivita' di banda e DX Cluster**: tolti l'aggancio alle righe e l'«ancora» dello scorrimento, che facevano scendere la lista a ogni riga nuova in cima; a ogni periodo (o spot) nuovo la lista torna in cima. Le decodifiche di un periodo si aggiungono tutte insieme (un solo ridisegno).
- **QSO a log al primo RRR** (come con RR73); se l'altro ripete il rapporto, al massimo 5 RRR poi stop; niente doppio log al suo 73.
- **Log immediato**: il QSO appena messo a log compare subito in cima al pannello Log, prima che Log4OM lo scriva. Riga, suono e lampeggio partono nello stesso istante: verde fluo che pulsa per 5 s con una luce che scorre, poi si dissolve.
- **Comandi dentro Bande aperte** (al posto di continenti e record): Tx, Rx e Rapporto su una riga; Hold Tx Freq, Tx/Rx Split, Log QSO e Canc DX in una riga. Tolti dal pannello Trasmissione i pulsanti e la scritta Hound.
- **Potenza RF ricordata**: quella scelta con + e − si rimette a ogni collegamento della radio; avviso se la radio la rifiuta.
- **DXpedition in onda**: spottata negli ultimi 15 minuti, riga arancione che lampeggia e «IN ONDA» con frequenza e modo.
- **Avviso senza CAT**: provando a trasmettere senza radio collegata compare un avviso (la ricezione resta libera).
- Trasmissione senza la riga sotto il DX; bandiera di Attivita' di banda piu' grande.
- **Coda nella Trasmissione**: accanto al blocchetto giallo del DX, tra il DX e RX/TX, su una riga (al massimo 3 nominativi e «+n»); i messaggi non scendono piu'.

## 0.11.168 - 2026-11-07
- **Coda**: le stazioni accodate hanno l'etichetta «IN CODA n» (fondo azzurro) e restano ferme sotto la stazione chiamata, nell'ordine della coda; dopo il log salgono di un posto.
- **Attivita' di banda**: il ritorno in cima dopo 15 s cerca il contenitore che scorre davvero (lista, pannello o blocco), quindi funziona anche nella pagina a blocchi.
- **Aggiornamenti**: «Controlla ora» dalle Impostazioni (finestra sempre davanti) apre la locandina li', non dietro nella finestra principale.
- **Messaggi dell'autore**: Aurora legge ogni ora i messaggi pubblicati dal servizio dei rapporti (`/v1/messaggi`) e li mostra una volta sola come cartolina con il suono (tema festa per gli auguri).

## 0.11.167 - 2026-11-07
- **Prestazioni**: undici componenti leggono solo i campi dello stato che usano (`useStatusPick`), la Stazione non passa piu' lo stato intero a Trasmissione, Comandi e barra di stato, DX Cluster/Log/Bande aperte sono `memo`: modifiche alla pagina da 749 a 405 ogni 15 s (DX Cluster da 407 a 31). Striscia CQ a 20 passi/s, S-meter ridisegnato al massimo 25 volte/s, barra in basso 2 volte/s; niente aggiornamenti a finestra nascosta.
- **Aggiornamenti**: «Controlla aggiornamenti» apre sempre la locandina (anche se rimandata); se si e' gia' aggiornati dice «Aurora e' aggiornata» con le novita' della versione installata.
- **Trasmissione senza CAT**: avviso «non puoi trasmettere, la radio non e' collegata» (la ricezione senza CAT non e' mai limitata).
- **Finestre staccate**: nascono grandi quanto il pannello sullo schermo, mai a tutto schermo; ridimensionabili.
- **Bande aperte**: record di distanza piu' visibili (nominativo in oro, km in verde).
- **Aggiornamenti**: controllo automatico ogni 3 ore di fabbrica (prima 6).

## 0.11.166 - 2026-11-07
- **Attivita' di banda**: il ritorno all'ultima stazione dopo 15 s funziona davvero. Il conto riparte solo quando scorre la persona (rotella, dito, tasti, barra); gli spostamenti della lista all'arrivo delle stazioni nuove (ogni 15 s) lo facevano ripartire all'infinito. Il ritorno e' immediato (lo scorrimento morbido veniva annullato).
- Prova locale: la cartolina dell'agente nel tray suona un accordo crescente (con una nota in piu' per gli aggiornamenti).

## 0.11.165 - 2026-11-07
- **Tema automatico**: il pulsante del tema passa da Scuro a Chiaro ad Automatico (segue Windows e cambia con lui).
- **Log**: dopo un QSO il pannello rilegge Log4OM subito e poi dopo 1,5, 4 e 8 s (prima fino a 10 s di ritardo); caratteri del pannello 0,7 px piu' piccoli.
- **Attivita' di banda**: etichette piu' strette (4,3rem, 8,5 px) e centrate; lo spazio va al messaggio e a bandiera e paese (paese 11 px, bandiera piu' grande).
- **Schede**: bordo viola di Aurora.
- **Tema chiaro**: la riga in trasmissione ha il testo scuro (prima bianco, illeggibile).
- **Rapporti dei crash leggibili subito**: insieme al pacchetto di un crash parte un riassunto (l'inizio del rapporto di testo, gia' ripulito) che il servizio salva nel suo indice: la causa si legge senza scaricare lo zip.
- **Impostazioni**: titolo «Funzioni di Aurora» e nome della scheda aperta piu' evidenti.
- Prova locale: filigrana «PROVA LOCALE» e pagina «Agente nel tray» (prototipo) solo nella grafica compilata con `VITE_AURORA_PROVA=1`.

## 0.11.164 - 2026-11-06
- **Pagine che scorrono**: su schermo largo solo la Stazione resta tutta nella finestra; Fox, Propagazione e le altre pagine scorrono di nuovo fino in fondo (la parte sotto restava nascosta).
- **Splash**: mostra l'autore completo.
- **Bande aperte**: record di «Oggi» solo dagli spot di oggi (UTC), «7 giorni» di calendario, archivio dei record rovinato non fa più cadere la scheda; continenti più precisi (Alaska e Aleutine in NA, Azzorre in EU, Panama in NA).
- **Conferme**: la finestra non si chiude due volte con Esc e clic insieme.
- Tolto codice non più usato (mini-mappa intera di WorldMap, calcolo `--foxc-top` della Fox).

## 0.11.163 - 2026-11-06
- **Pulsante del modo** (FT8, FT4...): il modo scelto e' ben in evidenza (bordo pieno, alone, testo marcato).

## 0.11.162 - 2026-11-06
- **Bande aperte**: al posto della mini-mappa, «Continenti che ti ascoltano» (stazioni PSK Reporter per continente, stimato dal locatore) e «Record di distanza» di oggi e degli ultimi 7 giorni.
- **Attivita' di banda**: se si scorre e poi la si lascia per 15 secondi torna da sola all'ultima stazione ricevuta (ogni scorrimento fa ripartire il conto).
- **Liste e tabelle che scorrono** (Attivita' di banda, Log, DX Cluster, DXpedition, Fox): si fermano all'inizio di una riga, senza righe tagliate.
- **Trasmissione**: pulsanti QSO tornati alla misura originale; i cursori Rx e Pwr restano sempre visibili in fondo al pannello.
- **Mappa piccola intera** (`WorldMap` con `whole`): tutte le terre dentro il riquadro e cartina ripetuta ai lati.

## 0.11.161 - 2026-11-06
### Corretto
- Trasmissione: i cursori Rx e Pwr restano sempre visibili in fondo al pannello anche quando è basso (0.11.160: potevano finire sotto il bordo); distanze fra i pulsanti a 6 px.

### Modificato
- Statistiche: riquadri dei numeri alti uguali, «Per banda» con numeri allineati a destra, scheda DXCC a tutta larghezza.

## 0.11.160 - 2026-11-06
### Aggiunto
- Bande aperte: mini-mappa NASA di chi ti ascolta (PSK Reporter) con le linee dalla propria stazione e il collegamento alla Mappa DX.
- Fox: Tx/Rx Split nella cascata.

### Modificato
- Bande aperte: Giorno e Notte con caselle uguali, tabella a tutta larghezza.
- Mappa DX: planisfero sempre intero in altezza (da +82° a -60°), ripetuto ai lati.
- Fox: cascata uguale a quella della Stazione (barra, filtro, spot, righello); «Messaggi ricevuti» alto quanto la colonna con la cascata.
- Trasmissione: pulsanti QSO più grandi (25 px, 10,5 px), 10 px fra i pulsanti, cursori più in basso.
- Stazione: display allineato al bordo destro di Bande aperte e centrato anche con la pagina a blocchi; nazione a 9,2 px, etichette degli stati a 9 px; la scritta del Filtro solo nel suggerimento.
- Impostazioni: Aggiornamenti e Dati della stazione riordinati; la cartella dei crash passa in Assistenza.
- Conferme (Prova PTT, storico, copia di sicurezza, cambio banda dal telefono) nella grafica di Aurora invece di quella del browser.

### Corretto
- Prova CAT: aspetta l'esito del collegamento (prima diceva «non risponde» mentre si collegava).
- Prova PTT: aspetta l'inizio del periodo di trasmissione (prima spegneva il Tune prima che partisse).

## 0.11.159 - 2026-11-06
- **Crash corretto**: accendendo la radio dopo Aurora, la ripresa automatica dell'audio faceva partire il decodificatore fuori dal suo motore asincrono e Aurora si chiudeva («there is no reactor running», 0.11.155-0.11.158).
- **Uscita audio**: un attimo di ritardo della scheda (underrun) non la dava piu' per persa; prima la trasmissione seguente falliva con «il dispositivo non risponde piu'».
- **Blocchi della finestra**: il salvataggio della posizione delle finestre non si fa piu' sul thread della finestra, e spostare o ridimensionare a lungo non e' scambiato per un blocco.
- **Guida**: il doppio clic durante la trasmissione cambia il messaggio al volo (dalla 0.11.157).

## 0.11.158 - 2026-11-06
### Modificato
- Attività di banda e CQ: colonne a 10,5 px (km a 9,5 px), niente linea fra bandiera e paese, paese accostato alla bandiera, colonna dei km a larghezza fissa e allineata, più spazio alle etichette.
- Display a frontalino (FT-2000, IC-7610) nella Stazione: 10 px più alto e centrato fra barra del menu e pannelli.

## 0.11.157 - 2026-11-06
### Modificato
- Doppio clic su un'altra stazione durante la trasmissione: nello stesso periodo il messaggio in onda si sostituisce al volo (niente arresto del Tx); nel periodo opposto la trasmissione si ferma come prima.
- Attività di banda e CQ: caratteri più piccoli, bandiera e colonna dei km strette, più spazio ai messaggi.

## 0.11.156 - 2026-11-06
### Modificato
- Pagina principale a blocchi con misure fisse: Attivita' di banda, Log, DX Cluster, Bande aperte, Trasmissione, CQ e novita', Cascata. Si scambia di posto a destra e a sinistra trascinando la barretta del titolo; tra due finestre vicine un divisore stringe una e allarga l'altra.
- Trasmissione contiene anche i comandi del QSO (compatti) con i cursori Rx e Pwr in una riga; Abilita Tx e AutoTX accesi sono rossi. La scheda QSO separata non c'e' piu'.
- CQ e novita': i CQ in una fascia orizzontale su due righe che scorre da sola, sotto le DXpedition su una riga (anche quelle in arrivo fino a 120 giorni).
- Cascata: barra dei comandi, righello con le parentesi Tx e Rx, spettro sempre visibile sotto la cascata e a sfondo nero.
- Mappa DX: solo gli sfondi della NASA (Blue Marble di giorno, City Lights di notte).
- DX Cluster: colonne di larghezza fissa e allineate, Commenti visibile.
- Barra di stato in fondo con l'ora UTC, le decodifiche e il periodo.
- Impostazioni in una finestra a parte (1040x760): 15 schede, Prova CAT e Prova PTT, Annulla, Applica e Salva; le voci del motore partono solo con Applica o Salva.

### Aggiunto
- Bande aperte: condizioni di propagazione per giorno e notte e le tre stazioni piu' lontane che ti hanno ascoltato (PSK Reporter).
- I sei messaggi Tx si possono scrivere a mano (Invio o uscita dal campo li conferma, Esc annulla); il motore li tiene finche' non vengono rigenerati.
- Analisi a priori (AP) anche in FT4 (nominativo, DX, CQ) e collegata al motore proprio anche in FT8.
- Elenco dei nominativi conosciuti (log + stazioni ascoltate, salvato in `known_calls.txt`): filtra i falsi decode deboli, attivo da 300 nominativi.
- Controllo del locatore: scarta i decode deboli o AP con un quadrato troppo lontano dal paese del nominativo (oltre 5500 km dal centro).

### Corretto
- Con Abilita Tx acceso, Wait and Pounce non si arma: ora il pulsante e' grigio e lo spiega.
- Il pulsante Ripristina non sposta piu' le finestre.

## 0.11.155 - 2026-11-05
### Corretto
- Mappa DX: stazioni in onda, quadrati QSX/CQ/CQDX/QRZ e linee «Chi chiama chi» non comparivano (l'ora dei messaggi è in ms dalla mezzanotte UTC, era confrontata con l'ora completa).
- Mappa DX: il menu per staccare la mappa non resta sotto la cartina.
- Mappa DX: la notte è più scura (predefinito 0,75; i valori salvati più chiari delle prime versioni si alzano una volta sola).

## 0.11.154 - 2026-11-05
### Modificato
- La vecchia «Mappa» esce dal menu (doppione della Mappa DX): `#/mappa`, le finestre staccate e l'ultima pagina ricordata aprono la Mappa DX; tolta anche da Guida e Impostazioni › Finestre.

## 0.11.153 - 2026-11-05
### Corretto
- Radio configurata ma spenta: il display resta (spento, «Radio non risponde») invece del riquadro «Radio non collegata – Clicca per configurarla», che ora compare solo se la radio non è mai stata configurata.

## 0.11.152 - 2026-11-05
- **Linux**: il cursore Pwr ora abbassa davvero il segnale (prima si trasmetteva sempre al massimo, perche' il volume di Windows li' non c'e'); niente pulsante «Installa» degli aggiornamenti (era l'installatore di Windows), resta il link alla release con AppImage e .deb; OmniRig non e' piu' proposto tra i CAT.
- **Radio spenta e riaccesa durante l'uso**: se la scheda audio della radio sparisce (radio spenta, cavo USB mosso) ricezione e trasmissione si riprendono da sole appena torna, senza riavviare Aurora; intanto un avviso spiega cosa succede.
- **Blocchi del programma**: la finestra «Salva con nome» aperta a lungo non e' piu' scambiata per un blocco; il rapporto di un blocco dice cosa stava facendo la finestra e quanto e' durato.

## 0.11.151 - 2026-11-05
### Aggiunto
- Mappa DX: linee dalla propria stazione a chi l'ha ricevuta (PSK Reporter), con interruttore e colore nel menu.

### Modificato
- Mappa DX: i quadrati delle stazioni sentite restano ricordati finché Aurora è aperta, così le linee «Chi chiama chi» compaiono anche senza quadrato nell'ultimo messaggio.

## 0.11.150 - 2026-11-05
### Aggiunto
- Mappa DX: propagazione (mappa di calore e quadratini PSK Reporter, Spot RX, durata massima), linee «Chi chiama chi» tratteggiate e animate personalizzabili, centro del paese se manca il quadrato, quadrati in onda QSX/CQ/CQDX/QRZ divisi in triangoli con il log, legenda; puntini delle stazioni facoltativi.
- Guida: voce «Mappa DX».

## 0.11.149 - 2026-11-05
### Aggiunto
- Mappa DX (menu): sfondi, luminosità, colore di fondo, notte automatica, linea grigia con crepuscoli, Sole e Luna, stazioni in onda colorate che sbiadiscono, linee ad arco animate, quadrati lavorati/confermati per banda e modo, clic con quadrato, distanza, paese e zone CQ/ITU; staccabile.
- `/api/v1/map/worked` legge gli stessi log della scheda DXCC e restituisce anche `cells` (quadrato, banda, modo, conferme).

### Corretto
- Display staccato: niente barre di scorrimento quando lo si ridimensiona.

## 0.11.148 - 2026-11-05
- **Propagazione in finestra a parte**: si stacca solo la mappa «Chi mi ha ricevuto», a tutta finestra (prima tutta la pagina).

## 0.11.147 - 2026-11-05
- **Finestra del display staccato**: si porta alla misura esatta del display (`plugin:window|set_size`, permesso `core:window:allow-set-size` per `finestra-*`), senza fondo nero in piu'; dopo un ridimensionamento dai bordi o con la maniglia la finestra segue il display in proporzione.

## 0.11.146 - 2026-11-05
- **Display della radio da solo**: la sua finestra a parte e' senza cornice (`decorations(false)`) e si sposta dal bordo o dalla presa ⠿ (`data-tauri-drag-region`, permesso `core:window:allow-start-dragging` per le finestre `finestra-*` in `capabilities/finestre.json`); ⤓ la rimette nella principale. Anche le altre finestre a parte (un pannello, o piu' pannelli in riga/colonna) sono senza cornice e si spostano dalla barretta del blocco; solo la dashboard a blocchi resta una finestra normale.

## 0.11.145 - 2026-11-05
- **Orologio**: l'avviso «Orologio sbagliato» e' un pulsante che corregge subito l'ora di Windows (se Windows non lo permette apre le impostazioni dell'orologio); soglia di fabbrica 500 ms invece di 200 (FT8 tollera bene qualche decimo, e l'orologio di Windows deriva di centinaia di ms), chi aveva 200 passa a 500.

## 0.11.144 - 2026-11-05
- **Display in finestra a parte**: maniglia nell'angolo in basso a destra per ridimensionare il solo display in proporzione (CSS `zoom`, da 0,3 a 8 volte), indipendente dalla finestra; doppio clic torna ad adattarsi alla finestra; misura ricordata (`aurora-display-scala`).

## 0.11.143 - 2026-11-05
- **Pulsantino per staccare il display**: passandoci sopra la lente (zoom 1,5) non si apre piu' e si chiude se era aperta; prima copriva il menu ⧉ e lampeggiava.

## 0.11.142 - 2026-11-05
- **Interruttori al primo clic**: lo stato chiesto resta per 2,5 s (`lib/pendingControls.ts`) cosi' la prima rilettura del motore, che poteva arrivare prima dell'applicazione, non riporta indietro Abilita Tx e gli altri (Comandi, QsoSwitches, telefono).
- **Associazione del telefono**: con il QR in vista l'elenco dei dispositivi si rilegge ogni 2 s (prima mai); appena il telefono compare, l'attesa finisce da sola e arriva l'avviso «Telefono associato».

## 0.11.141 - 2026-11-05
- **Display della radio in finestra a parte** (`display`, `DisplayFit.tsx`): pulsantino ⧉ nell'angolo in alto a destra del display (bianco su fondo scuro, compare al passaggio); nella finestra il display scala con CSS `zoom` mantenendo le proporzioni; nella principale resta solo un segnaposto. Anche in Impostazioni › Finestre.
- **Pagina Log con log grandi** (segnalato con 71 252 QSO): la tabella disegnava tutte le righe e la pagina si bloccava; ora 300 per volta con «Mostra altri»; importazione e lettura erano gia' veloci (71 000 QSO in pochi secondi).

## 0.11.140 - 2026-11-05
- **Errore «libhamlib-4.dll» durante l'aggiornamento**: il rigctld di Aurora sopravviveva alla chiusura del programma e teneva la DLL; l'installatore ora lo ferma con `taskkill /FI "MODULES eq libhamlib-4.dll"` (senza PowerShell), poi con PowerShell solo per quello della cartella di Aurora, fino a quattro tentativi.
- **Impostazioni › Audio**: la «Cartella dei file audio» non mostra piu' una cartella rimasta da JTDX; fuori dalla cartella di Aurora non vale (come gia' faceva il core) e compare quella di Aurora.

## 0.11.139 - 2026-11-05
- **Impostazioni › Audio**: cursore del volume di Windows sotto l'ingresso (registrazione, `/api/v1/input-level`) e sotto l'uscita (trasmissione Pwr, `/api/v1/output-level`), si invia al rilascio (`settings/DeviceVolume.tsx`).
- **Dashboard a blocchi**: 12 colonne e 24 righe che seguono la finestra in larghezza e in altezza; il primo blocco riempie la finestra (prima restava uno spazio grigio vuoto).

## 0.11.138 - 2026-11-05
- **Dashboard a blocchi** (finestra `#/finestra/dash`, `GridBoard.tsx`): griglia a 12 colonne, ogni elemento si trascina dalla barretta e si ridimensiona dall'angolo, gli altri blocchi si spostano e risalgono; posizione e misura ricordate. Si sceglie dal menu ⧉ («Nella dashboard a blocchi») e in Impostazioni › Finestre.
- **Finestre a parte che lampeggiavano e si chiudevano** (0.11.137): la finestra nuova non trovava ancora il suo gruppo e si chiudeva; ora il contenuto viaggia anche nell'indirizzo (`?items=`) e la finestra si chiude solo se il gruppo c'era ed e' stato svuotato.
- **Barra dei pannelli**: le scritte a destra (es. «QSO nel log») si spostano per non coprire il pulsantino ⧉.

## 0.11.137 - 2026-11-05
- **Impostazioni › Finestre**: «Dove sta ogni elemento» per i 7 pannelli, la Mappa e la Propagazione (finestra principale, finestra nuova, accanto a una finestra a parte, nascosto) al posto delle caselle «Pannelli mostrati»; «Finestre a parte aperte» con Mostra, Rimetti e Rimetti tutto; «Ripristina la disposizione» rimette anche tutto nella finestra principale (`settings/WhereTab.tsx`).
- **Installazione piu' veloce**: niente PowerShell per chiudere Aurora (solo `taskkill`, mezzo secondo); PowerShell solo se la cartella di Hamlib resta bloccata, al massimo due volte da 6 s. Nella 0.11.135-136, su PC dove PowerShell non risponde, l'installazione restava ferma fino a un minuto.

## 0.11.136 - 2026-11-05
- **Finestre a parte**: rimesso l'ultimo elemento (⤓) la finestra si chiude da sola; nel programma per Windows `window.close()` non bastava, ora la pagina chiede `/__chiudi-finestra` e il guscio chiude la finestra (`on_navigation`).
- **Mappa bianca nella finestra a parte**: la finestra nasce nascosta e Leaflet calcolava uno zoom infinito con larghezza zero; ora la misura si prende solo quando c'e' e la vista si rimette a posto.
- **Rimetti tutto**: con finestre a parte aperte, accanto a lingua e volume compare un pulsantino ⤓ che riporta tutto nella finestra principale e chiude le finestre a parte.

## 0.11.135 - 2026-11-05
- **Installatore fermo all'inizio** (segnalato su un PC aziendale): prima `taskkill` di Aurora, poi PowerShell con tempo massimo (`/TIMEOUT` 15 s e 8 s, `-NonInteractive -ExecutionPolicy Bypass`); se PowerShell non risponde si prosegue; `Get-Process` invece di `Get-CimInstance` (WMI lento) per il rigctld di Aurora. Immagini dell'installatore senza la versione scritta dentro (mostravano 0.11.46).
- **Finestre a parte**: posizione, misura e massimizzazione ricordate per ognuna (`<etichetta>.json` accanto a `finestra.json`), anche all'uscita di Aurora.

## 0.11.134 - 2026-11-05
- **Finestre sul secondo schermo** (prima prova): pulsantino ⧉ nella barra di ogni pannello della Stazione e accanto ai titoli di Mappa e Propagazione; l'elemento va in una finestra a parte (`#/finestra/<id>`, creata dal guscio sul secondo schermo se c'e', ridimensionabile) e sparisce dalla finestra principale. Più elementi nella stessa finestra, in riga o in colonna, con divisore; ⤓ li rimette; la X li riporta nella principale. Le finestre si riaprono all'avvio (`lib/detached.ts`, `SoloWindow.tsx`). Non su telefono, tablet e PC collegati da remoto. Da fare: posizione e misura ricordate per ogni finestra.

## 0.11.133 - 2026-11-05
- **Radio accesa dopo Aurora**: se la scheda audio della radio non c'e' all'avvio (radio spenta, cavo USB staccato), Aurora riprova ogni 5 s e la ricezione parte da sola appena compare; intanto un avviso spiega cosa succede. Prima serviva riavviare Aurora.

## 0.11.132 - 2026-11-05
- **Decodifica FT8 piu' sensibile sui QSO in corso**: se 30 s prima nello stesso punto c'era un messaggio, Aurora prova a ritrovarlo o a leggere il suo seguito (rapporto, RRR, RR73, 73), come JTDX; in Modo SWL con la risincronizzazione sui toni attesi. Nelle prove il seguito di un QSO a -23 dB si legge 18 volte su 20 invece di 0, senza messaggi falsi in piu'.
- **Modo SWL**: la sottrazione dei segnali decodificati usa il filtro corto di JTDX per l'ascolto (`NFILT2`), che segue meglio i segnali con evanescenza.
- **Messaggi della radio nella lingua scelta** (issue #1): stato ed errori di CAT, Hamlib, OmniRig, PTT, porta occupata e rilevamento della radio («il nome … contiene il modello»), registro delle automazioni, errori dell'audio ed esiti degli invii ai servizi (LoTW, eQSL, PSK Reporter, DX Summit, TCP), che il core scrive in italiano, ora si leggono in inglese, tedesco, francese, spagnolo e portoghese (`app/src/lib/coreText.ts`).
- **AGCc anche in FT4**: la compensazione dell'AGC della radio ora vale anche in FT4 (nelle prove, a -17 dB 15 periodi decodificati su 20 invece di 3).
- **Decodifica lenta**: se il PC impiega spesso piu' del 70% del periodo a decodificare compare un avviso (Multithread, Modo SWL, programmi pesanti) e parte un rapporto anonimo con tempi, processori e opzioni.

- **Audio, meno blocchi persi**: il thread che legge la scheda audio gira a priorita' alta (MMCSS su Windows) e non alloca piu' memoria a ogni blocco; nel rapporto dei blocchi persi c'e' anche la causa indicata da Windows.
- **Rapporti piu' chiari**: i blocchi audio persi riportano anche da quanti minuti, quanti al minuto e il tipo di ingresso (USB, integrata, virtuale; mai il nome), frequenza, canali e formato. Il nominativo o locatore da compilare non e' piu' un errore segnalato ma un avviso.
- **Avvisi sullo schermo** (stesse schede della diagnosi, sei lingue): blocchi audio persi (cavo USB, risparmio energetico), trasmissione senza radio, OmniRig che non risponde (ora tre tentativi). **Verifica tutto** (Impostazioni › Assistenza): controlla stazione, radio, audio, orologio e telefono e porta dove sistemare. **Porta occupata**: il messaggio dice quale programma la usa (Windows).
- **Riquadro «Radio non collegata»**: non si sovrappone piu' alla barra in alto ne' al pannello Comandi, ha spazio sopra e sotto.
## 0.11.131 - 2026-11-04
- **Splash di apertura**: il display della radio (livello 1001 dalla 0.11.129, quasi quadrati 1050) compariva sopra; ora display a livello 1 e splash a 2000.

## 0.11.130 - 2026-11-04
- **Display in testata**: fuori dal flusso della riga (`position: absolute`), centrato fra il bordo della barra del menu e i pannelli; non si sovrappone e non sposta nulla. Frontalini FT-2000/IC-7610 8 px sopra e sotto; con gli estesi da 90 la riga ha `min-height` quanto basta (4 px sopra e sotto). Tolta la salita sul bordo della barra della 0.11.129.

## 0.11.129 - 2026-11-04
- **Frontalini FT-2000 / IC-7610**: altezza del disegno (`height: auto`) invece del riquadro di 90, niente striscia vuota sotto; PWR alto quanto il frontalino.
- **Attività di banda / CQ**: colonne della distanza e dell'etichetta 7 px più strette in tutte le larghezze.
- **Display esteso alto 90 senza spostare niente**: la riga in alto resta alta quanto i comandi a sinistra, il display sale di 22 px sul bordo basso della barra del menu (in primo piano) e finisce dove cominciano i pannelli.
- **Lente del display** (passaggio del mouse) ingrandita 1,5 volte invece di 2: copre meno i pannelli.

## 0.11.128 - 2026-11-04
- **Display estesi** 640 × 90 punti (prima 80), anche anteprime, invito «Clicca per configurare» e blocco PWR.
- **Attività di banda / CQ** (solo PC): testo del messaggio 1 punto più piccolo (`calc(0.8rem - 1px)`).

## 0.11.127 - 2026-11-04
- **QSL da HamQTH**: se QRZ.com (senza abbonamento XML) non manda LoTW/eQSL/diretta/manager, `GET /api/v1/callsign/{call}` completa con HamQTH (`Person::fill_from`), nome e città restano di QRZ; nuovo campo `bureau` (`qsl` di HamQTH) e lettera **B**.
- **Precaricamento** dei nominativi di Attività di banda (i 60 più recenti), come nel DX Cluster.
- **Testata**: con il display esteso lingua, volume e tema in fondo a destra, senza pallino; con il quasi quadrato restano dopo «Novità» col pallino.
- **Riga del QSO in corso**: l'etichetta (NUOVA STAZ. ecc.) tiene i suoi colori e resta leggibile.

## 0.11.126 - 2026-11-04
- **Display quasi quadrati** 330 × 130 (prima 110), centrati fra il bordo della finestra e i pannelli; la barra del menu si ferma prima del display con l'angolo arrotondato.
- **Display estesi**: stesso spazio sopra e sotto per ogni tipo (la regola prima valeva solo per l'invito «Clicca per configurare»).
- **Documentazione**: `docs/cat4om-protocollo.md`, il protocollo nativo di CAT4OM (WebSocket JSON, canali Control e Management, comandi, eventi, audio in rete) per l'integrazione.

## 0.11.125 - 2026-11-04
- **QSO in corso**: in Attività di banda/CQ la stazione chiamata compare in una sola riga ferma (in cima, in fondo se l'elenco è rovesciato) con il messaggio più recente; colore per fase: giallo chiamata, arancio rapporto, verde R+rapporto, blu chiusura; a DX libero torna a scorrere (`DecodeList`).
- **QSL da QRZ.com e HamQTH**: `lotw`, `eqsl`, `mqsl`/`qsldirect`, `qslmgr`/`qsl_via` letti e passati in `GET /api/v1/callsign/{call}`; lettere L E D accanto alla Stazione DX nei Comandi, righe ✔/✖ nel riquadro del nominativo, che ora c'è anche in Attività di banda (non sul telefono).
- **Display**: estesi 640 × 80 centrati fra menu e pannelli; quasi quadrati 330 × 110.
- **Testata**: lingua, volume e tema piccoli con ogni display, subito dopo «Novità» e staccati da un pallino colorato; tolto il logo a destra.
- **Telefono**: tacca rossa di chi mi chiama sottile e dentro la riga; sotto il QR il consiglio per Chrome su Android (connessioni sicure, rete locale, Firefox).

## 0.11.124 - 2026-11-04
- **Log dopo RRR senza 73**: molte stazioni non rispondono al RRR; all'ultimo tentativo di chiusura (o dopo 3 senza limite scelto) il QSO va a log, o si apre la conferma, invece di essere abbandonato (`qso-native/src/sequencer.rs`).
- **Telefono**: tasto «Tx/Rx Split» a destra sulla riga della stazione chiamata nel riquadro Messaggi Tx.
- **Pannello Log**: colonna del paese visibile anche nella finestra stretta (i rapporti si tolgono per primi), con i puntini se non ci sta.
- **Attività di banda / CQ**: bandiera, paese e distanza 10 px più a destra, più spazio al messaggio.
- **Display estesi** a 640 × 75 punti (prima 70); **LED essenziale** con S, Po e SWR sulla riga della frequenza, sotto i pulsanti.

## 0.11.123 - 2026-11-04
- **Telefono bloccato dal firewall, corretto**: se alla domanda di Windows «Consenti l'accesso» si premeva Annulla, Windows creava regole di blocco che vincono su ogni permesso, e «Consenti Aurora» non bastava. Ora «Consenti Aurora» (Impostazioni › Smartphone/Tablet) toglie i blocchi su Aurora e aggiunge il permesso per il programma e per la porta TCP, su ogni rete (anche «Pubblica»); il controllo della rete riconosce anche la regola della porta e non segnala più la rete «Pubblica» quando il permesso c'è.
- **QR del telefono più sicuro**: con il PC su più reti (cavo e Wi-Fi) nel QR va per primo l'indirizzo della Wi-Fi, dove è quasi sempre il telefono; sotto il QR compaiono gli altri indirizzi del PC, ognuno con il suo QR piccolo («il telefono non apre la pagina? prova il successivo»), e il consiglio di inquadrarlo con la fotocamera e aprirlo in Chrome o Safari, non dentro Messenger o WhatsApp. Sei lingue.
- **Diagnosi dell'associazione dal telefono**: se un codice scade senza associazione, Aurora manda un rapporto anonimo con la causa probabile: telefono mai arrivato (rete diversa, dati mobili, isolamento della Wi-Fi), rete di Windows «Pubblica», firewall senza regola, indirizzo del QR di un adattatore virtuale o senza indirizzo dal router; oppure telefono arrivato ma codice sbagliato o scaduto. Solo tipi, mai indirizzi o nomi (informativa privacy aggiornata).
- **Finestra di conferma del log rifinita**: nominativo in evidenza, banda, modo, frequenza e ora a etichette, campi in due colonne anche sul telefono, «Scarta» e «Registra» affiancati; provata su PC (chiaro e scuro), iPhone 13 e iPhone SE.
- **Telefono**: nel DX Cluster e nel Log il nome del paese accanto al nominativo, dopo la bandiera (più piccolo; accorciato con i puntini se non c'è spazio).
- **Conferma prima di registrare il QSO** (Impostazioni › Sequenza › «Registrazione log» › «Richiedimi di loggare il QSO», spento di fabbrica): a QSO concluso si apre una finestra con nominativo, locatore, rapporti, nome, città e commento correggibili, «Registra» (anche con Invio) o «Scarta». Prima la voce esisteva ma non faceva nulla. Diversamente da JTDX non esclude «Messa a log automatica», che decide solo come finisce la trasmissione. Se la voce si spegne con QSO in attesa, vanno a log; oltre 20 in attesa il più vecchio va a log da solo. Sei lingue.
- **Prove dell'interfaccia** allineate alla pagina Novità compatta e al controllo della rete nella scheda Smartphone/Tablet (850 su 850).
- **Rapporti audio**: poche perdite di campioni sono informazione nel registro; avviso (e rapporto) solo da 100 in su.

## 0.11.122 - 2026-11-04
- **Locandina dell'aggiornamento**: finche' il primo controllo non e' fatto la finestra lo chiede ogni 5 s (`UpdatePoster`, `UpdateBar`); prima, con l'avviso gia' dato a un avvio precedente, aspettava la lettura ogni 10 minuti.

## 0.11.121 - 2026-11-04
- **OmniRig che non risponde**: il PTT spiega di controllare porta e modello di Rig1 e la radio accesa, o di passare a Hamlib (dai rapporti: mezz'ora di trasmissioni fallite su una stazione).
- **Telefono**: il riquadro del DX Cluster non compare se il cluster e' spento in Aurora.

## 0.11.120 - 2026-11-04
- **Associazione del telefono**: indirizzi del QR senza adattatori virtuali (WSL, Hyper-V, VirtualBox, VPN, tunnel) e con prima 192.168.x; nella scheda la rete Wi-Fi del PC, l'indirizzo scelto, l'avviso se la rete e' «Pubblica» o il firewall blocca Aurora con «Consenti Aurora» (`GET /api/v1/lan/check`, `POST /api/v1/lan/allow`), i consigli per il telefono.
- **Finestra**: si ricollega da sola se il flusso resta muto per 8 s (prima si fermava finche' non la si ricaricava).
- **Novita'**: una riga per versione, filtri per tipo, la versione in uso aperta.
- **Display quasi quadrato** alto 120 punti, banda passante visibile; **suono dello splash** una volta per avvio; controllo della versione nuova 8 s dopo l'apertura.

## 0.11.119 - 2026-11-04
- **Porta del CAT scrivibile**: oltre alle COM accetta un indirizzo di rete (`127.0.0.1:4532` per «Hamlib NET rigctl», flrig, rigctld di un altro programma); avviso se la condivisione della radio usa la stessa porta.
- **CQ e novita'**: colonna del paese con larghezza minima (niente piu' «S..»).
- **Display quasi quadrato** messo sulla pagina sopra la testata (prima finiva sotto, sopra il pannello Comandi).

## 0.11.118 - 2026-11-04
- **Pannelli da togliere**: Impostazioni › Finestre › «Pannelli mostrati» toglie o rimette ogni pannello della stazione (cascata, attività di banda, log, DX Cluster…); «Ripristina la disposizione» li rimostra tutti (richiesta di un utente). Sei lingue.
- **Import ADIF grandi**: limite del file portato da 64 a 256 MB (un log di 70 mila QSO esportato con tutti i campi superava i 64 MB); se il file è troppo grande il messaggio lo dice chiaramente invece di un errore generico.

## 0.11.117 - 2026-11-04
- **«Già lavorato»** solo per un nominativo davvero nel log (non per ogni stazione di un paese gia' fatto), spiegazione nelle sei lingue.
- **S-meter stimato** con la tilde anche nei display a lancetta nuovi.
- **Novita'** tenute alle ultime 40 voci; link diretti ad AppImage e .deb nei README; prove dell'interfaccia allineate (846 su 846).

## 0.11.116 - 2026-11-04
- **Installazioni attive**: `POST /v1/attivo` nel Worker (tabella D1 `attivi`, una riga per installazione e giorno, 90 giorni) e `GET /v1/attivi` per il proprietario; nel core `Rapporti::segnala_attivo` una volta al giorno se `count_active` (acceso di fabbrica, si spegne in Impostazioni > Assistenza). Informativa privacy aggiornata.

## 0.11.115 - 2026-11-04
- **Menu Radio**: le anteprime degli stili estesi (`.rd-card--wide`) hanno la misura vera 640 x 70 invece della larghezza della pagina.

## 0.11.114 - 2026-11-04
- **Locandina della versione nuova** (`UpdatePoster.tsx`): al centro all'apertura, con le note della release, la data, «Note e download», «Piu' tardi» (fino alla versione dopo) e «Installa e riavvia» (aggiornamento firmato). Sei lingue.

## 0.11.113 - 2026-11-04
- **Sei display nuovi** (`ModernDisplays.tsx`, `modern-displays.css`): estesi `icdual`, `icblue`, `ledline` (640 x 70) e quasi quadrati `icblueq`, `icblackq`, `yaesuq` (330 x 140, fissi nell'angolo; con la classe `rd-square` le icone della testata si rimpiccioliscono). Indicatori solo se la radio da' il dato e se spuntati in «Display esteso: cosa mostrare»; clic che comanda la radio come gli altri pannelli.
- **Altezza dei display estesi**: da 64 a 70 punti; misure accanto a ogni stile e disposizione in Impostazioni › Radio.

## 0.11.112 - 2026-11-04
- **Log in una pagina**: `LogTransfer` (import/export ADIF) in cima a Impostazioni › Programmi collegati, sopra server UDP e invio ADIF; il riquadro del log vuoto porta li'.

## 0.11.111 - 2026-11-04
- **Avvisi della stazione**: la barra della diagnosi (`DiagnosisBar`) diventa una pila di schede fisse in basso a destra con chiusura per avviso (riappare se cambia); i pannelli non si spostano piu'.

## 0.11.110 - 2026-11-04
- **Decodifiche false senza radio**: un «CQ SU3NRA» a -25 dB su un PC senza radio (solo microfono). Con il picco del periodo sotto 0,02 (lo stesso «debole» della diagnosi) si spengono a7, a8 e l'analisi a priori; sotto 0,0005 (muto) il periodo non si decodifica ma la sequenza del QSO avanza lo stesso.

## 0.11.109 - 2026-11-04
- **Radio e log da configurare**: componente `SetupCta`; il display in testata, con il CAT scollegato o in errore, mostra solo «Radio non configurata / non collegata · Clicca per configurarla» (verso Impostazioni › Radio); il pannello Log vuoto porta a Statistiche › importazione del log. Sei lingue.

## 0.11.108 - 2026-11-04
- **Due schede audio uguali**: `match_device_name` prova prima il nome esatto (con il «2- »), poi il nome ripulito solo se una scheda sola corrisponde; prima la 0.11.105 poteva aprire la scheda sbagliata e la ricezione si fermava.

## 0.11.107 - 2026-11-04
- **Guida**: la voce «Installare Aurora» racconta la guida al primo avvio; nuova voce «Copia delle impostazioni» nei Problemi comuni (6 lingue).
- **Documentazione**: `docs/ripresa.md` allineata alla 0.11.106; TODO dai rapporti degli errori.

## 0.11.106 - 2026-11-04
- **Decodifica FT8 a tempo**: dai rapporti degli errori, un PC impiegava fino a 66 s per periodo e restava indietro. Nuova `Options::deadline`: dopo 11 s dall'inizio della decodifica non si comincia un'altra passata; i messaggi gia' trovati restano.

## 0.11.105 - 2026-11-04
- **Schede audio, dai rapporti degli errori**: il nome salvato si confronta decodificando `\xNN`, senza il numero «2- » che Windows aggiunge, e come ultima prova con la sola scheda tra parentesi (Windows in altre lingue); «Default Input/Output Device» e «predefinito» vogliono dire il dispositivo predefinito di Windows. Vale per cascata, trasmissione e livelli.
- **OmniRig assente**: «classe COM non registrata» diventa «OmniRig non e' installato: scegli Hamlib in Impostazioni > Radio».

## 0.11.104 - 2026-11-04
- **Copia delle impostazioni** (Impostazioni › Assistenza): zip sul Desktop con i file di configurazione e una copia coerente del log dei QSO; il ripristino controlla lo zip, mette i file in `ripristino` e li applica al prossimo avvio. Fuori password e chiavi (`*.secret`), dispositivi associati, storico e file dei rapporti.
- **Suono della schermata di avvio**: WebView2 bloccava l'audio prima di un clic; ora si sente.

## 0.11.103 - 2026-11-04
- **Modo senza audio**: lo stato della stazione (modo, periodo, frequenza) si pubblica subito, anche se nessun ingresso audio si apre; prima il selettore del modo restava «—» e non si apriva.

## 0.11.102 - 2026-11-04
- **Guida al primo avvio**: passo passo lingua, nominativo e locatore, scheda audio e radio (CAT o VOX), ogni passo saltabile; compare solo finche' manca il nominativo.
- **Testi**: nessun testo dice piu' che i dati vengono da JTDX o `wsjtx_log.adi`; le fonti sono il log di Aurora e i software esterni collegati in Impostazioni.
- **Servizi accesi di fabbrica**: PSK Reporter (chi ti ha ricevuto), propagazione (hamqsl.com), calendario delle DXpedition (NG3K) e DX Cluster partono accesi; si spengono dalle impostazioni. Chi li aveva gia' scelti trova le sue scelte. Restano spenti solo i servizi che chiedono un account (QRZ, LoTW, eQSL, ClubLog, HRDLog, Wavelog). Informativa privacy aggiornata.
- **DX Cluster con il nominativo di stazione**: non si scrive piu' nella scheda del cluster; Aurora usa quello dei dati di stazione (Impostazioni › Generali) e lo segue se cambia.
- **BBLogger**: destinatario pronto in Impostazioni › Programmi collegati › Integrazioni («+ BBLogger»: 127.0.0.1:2237, flusso WSJT-X e Logged ADIF), voce della Guida aggiornata nelle sei lingue e passi in `docs/integrazioni-log.md`.
- **Link Linux senza 404**: nei README i pulsanti AppImage e .deb aprono la pagina della release e la guida ha l'indirizzo completo; nella pagina web, finche' la release non ha i pacchetti Linux, i pulsanti portano alla release con un avviso.
- **Paesi e bandiere senza altri programmi**: il file dei paesi `cty.dat` (AD1C, country-files.com) e' dentro Aurora, aggiornato a ogni versione; prima Aurora lo cercava solo nell'installazione di JTDX e, senza JTDX, non mostrava bandiere, paesi ne' NEW ONE/NEW BAND.
- **Tolto il vecchio modo JTDX**: Aurora non fa piu' da schermo a JTDX (motore `AURORA_ENGINE=jtdx`, ponte UDP, comando della finestra di JTDX, lettura e modifica di `JTDX.ini`, riavvio di JTDX): resta solo il suo motore. OmniRig resta come driver della radio (solo frequenza).
- **Aurora indipendente**: all'avvio non legge piu' JTDX (ne' `JTDX.ini` ne' il suo log) e non ne prende motore, radio OmniRig, PTT, audio o porte UDP; `rigctld` e' solo quello incluso in Aurora (o, su Linux, quello del sistema), mai quello di altri programmi. Chi aveva impostato audio e radio in Aurora li ritrova; chi li aveva solo in JTDX li sceglie una volta in Impostazioni.
- **FT8/FT4 senza radio collegata**: il modo si cambia anche senza CAT (radioascolto), la radio resta dov'e'.
- **Bande bloccate**: il suggerimento spiega che si sbloccano collegando la radio in Impostazioni › Radio (prima diceva «AURORA_RIG=omnirig»), nelle sei lingue.
- **Linux** (non provata dall'autore, senza assistenza): compila dallo stesso codice di Windows; `scripts/compila-linux.sh` prepara AppImage e `.deb` con un comando, guida in sei lingue (`docs/linux.md`), sezione Linux nella pagina web e nei README; GitHub Actions controlla Linux a ogni push e allega AppImage e `.deb` a ogni release.
- **Pagina web**: download con linguette Windows / Linux e passi per Ubuntu·Debian·Mint, Fedora, Arch·Manjaro e compilazione, con pulsante «Copia» per ogni comando; pulsanti grafici Linux nei README; guida Linux ampliata (passo passo per distribuzione, primo avvio, disinstallazione, problemi comuni). Lo script installa anche Node.js 22 se manca o è troppo vecchio.

## 0.11.101 - 2026-11-04
- **File audio**: sempre nella cartella di Aurora (una cartella fuori, per esempio copiata da JTDX, torna a quella di Aurora).
- **Attivita' di banda**: bandiera e paese piu' a sinistra, nome del paese mezzo punto piu' piccolo.
- **Attivita' di banda**: colonna dei km sempre presente e larga uguale, linee dritte anche nelle righe senza distanza.
- **Radio**: «Impostazioni consigliate» allineate in alto a sinistra.

## 0.11.100 - 2026-11-04
- **Rapporti degli errori accesi di fabbrica** (domanda dopo un crash ed errori anonimi), con avviso una volta al primo avvio e collegamento a Impostazioni > Assistenza; informativa e Guida aggiornate. Da fare: la stessa informativa con le caselle nell'installatore.

## 0.11.99 - 2026-11-04
- **Attivita' di banda**: colonna di bandiera, paese e km piu' larga verso sinistra, il paese non si accavalla con i km.

## 0.11.98 - 2026-11-04
- **Trasmissione con Hamlib e un vecchio JTDX.ini**: se il PTT preso da JTDX e' OmniRig ma la radio e' collegata con Hamlib, Aurora usa il PTT della radio. Era il motivo per cui l'IC-7300 di un utente non andava in TX («PTT: radio non in linea»).
- **Rapporti degli errori attivi**: servizio online (aurora-rapporti.tizianocassone.workers.dev, R2 + D1, riepilogo protetto da ADMIN_TOKEN); i rapporti partono per chi li accende in Impostazioni > Assistenza.

## 0.11.97 - 2026-11-04
- **Rapporti degli errori** (Impostazioni > Assistenza, spenti di fabbrica): dopo un crash e automatici anonimi, con anteprima e pulizia dei dati personali; Worker Cloudflare in servizi/rapporti (non ancora online: finche' l'indirizzo e' il segnaposto non parte niente); informativa privacy in docs/privacy.md.
- **Bandiere**: grafie di NG3K e del cluster (Rodrigues I, Tokelau, Swains I, Pitcairn e altre).

## 0.11.96 - 2026-11-04
- **Assistenza**: scheda a se' nelle Impostazioni; «Manda per email» apre Gmail in Chrome gia' compilato; il campo email e' vuoto di fabbrica.
- **Attivita' di banda**: km visibili anche con il pannello stretto, colonna larga quanto il numero, niente doppia linea quando manca la distanza.
- **Telefono**: bandiera e paese seguono le opzioni di Schermo.

## 0.11.95 - 2026-11-04
- **Pacchetto per l'assistenza** (Impostazioni > Informazioni): zip sul Desktop con log, crash, configurazioni senza segreti, ultime righe di ALL.TXT e info.txt (versione, PTT effettivo, audio, porte, stato Tx); «Manda per email» con posta gia' compilata (indirizzo scelto dall'utente); voce nella Guida.
- **PTT**: senza PTT da JTDX si decide a ogni trasmissione da Impostazioni > Radio, senza riavvio.
- **Radio**: riquadro «Impostazioni consigliate» con elenchi allineati a sinistra.

## 0.11.94 - 2026-11-04
- **Guida riorganizzata** in sei gruppi con passi brevi e «Se non va»; nuove voci per Log4OM, LogHX3 e BBLogger2 via UDP (lato Aurora e lato log); docs/integrazioni-log.md aggiornato.
- **Fox**: cascata larga solo fino a «Messaggi ricevuti», che scende fino in fondo.
- **Attivita' di banda**: piu' spazio al messaggio ricevuto, carattere mezzo punto piu' piccolo.
- **Messaggi**: percorso giusto per «qualsiasi messaggio» (Programmi collegati) e per lo spot DXSummit (Servizi online).

## 0.11.93 - 2026-11-04
- **Aggiornamenti**: la versione nuova trovata ha la stella e la targhetta NEW.
- **crash\stderr.log**: via le righe di avvio e l'avviso innocuo di WebView2 «Failed to unregister class Chrome_WidgetWin_0» (compare alla chiusura della finestra e non e' un guasto); restano solo gli errori veri.

## 0.11.92 - 2026-11-03
- **Trasmissione senza JTDX**: il motore usava solo il PTT di JTDX (RTS/DTR/OmniRig) o il VOX; ora, senza PTT da JTDX, usa quello di Impostazioni > Radio (CAT attraverso Hamlib con `T 1`/`T 0`, oppure OmniRig). Era il motivo per cui IC-7300 e IC-7610 non andavano in TX.
- **Configurazione guidata della radio**: riquadro «Impostazioni consigliate per questa radio» con pulsante Applica (Icom, Yaesu, Kenwood), voce «Configurare la radio» nella Guida, avviso Icom sotto 115200 baud.
- **Impostazioni > Radio**: nomi delle voci su una riga.
- **Telefono**: un tocco chiama la stazione, i tocchi ripetuti non fanno ripartire la sequenza.
- **Documenti**: sezione Icom IC-7300 e IC-7610 in docs/cat-radio.md.

## 0.11.91 - 2026-11-03
- **Revisione del codice**: giallo solo per la stazione chiamata e la riga toccata (non per quelle in coda); il cluster del telefono non usa il testo cercato sul PC; l'accesso senza codice si cambia in memoria solo dopo averlo salvato.

## 0.11.90 - 2026-11-03
- **Telefono**: cluster con modo e chi ha fatto lo spot; log con bandiera; colonne allineate; stazione chiamata in giallo (anche appena toccata) e nel riquadro Tx; blocchi con bordo e titolo del loro colore; barra con la frequenza 2 px piu' in basso.

## 0.11.89 - 2026-11-03
- **Telefono**: cluster e log aperti all'avvio; cambio tema chiaro/scuro in alto a destra; barra con la frequenza un po' piu' su.

## 0.11.88 - 2026-11-03
- **Telefono e tablet sempre aggiornati**: la pagina confronta la sua versione con quella di Aurora sul PC (all'avvio, quando torna in primo piano e ogni minuto); se Aurora e' stata aggiornata toglie service worker e cache e si ricarica da sola.
- **Telefono**: pulsante ⟳ per ricaricare dal PC; barra di stato dell'iPhone piena e pagina piu' in basso (niente sfocatura); bandiere piu' grandi e colonna del paese piu' larga; titoli piu' alti.

## 0.11.87 - 2026-11-03
- **Telefono**: la pagina principale arriva sempre dalla rete (cache nuova del service worker), niente piu' versione vecchia dopo un aggiornamento; testata e pie' di pagina non disegnati; cluster con gli ultimi 5 spot; barra dei pulsanti piu' bassa.

## 0.11.86 - 2026-11-03
- **Telefono e tablet**: solo la pagina Stazione, senza testata, pie' di pagina e toast; bande, modi, filtri, macro, lingua e tema presi da Aurora sul PC; titoli e colonne compatti; la pagina non scorre di lato; doppio tocco su STOP = Canc DX.
- **Smartphone/Tablet** (Impostazioni): pagina compatta, QR piccolo; accesso senza codice dalla rete di casa che funziona e resta al riavvio (accesso-libero.txt).
- **DXpedition**: confini e paesi preparati in anticipo, la scheda si apre subito.
- **Elenchi**: colonna dei km 10 px piu' larga.

## 0.11.85 - 2026-11-03
- **Telefono**: attivita' di banda su una riga con colonne allineate, al massimo 10 righe in vista; tolta la riga «In onda»; schermata fissa senza zoom; spazio per la barra dell'iPhone.

## 0.11.84 - 2026-11-03
- **QR e aurora.local**: associazione del telefono inquadrando un QR; Aurora si annuncia in rete come aurora.local; il telefono ricorda gli indirizzi; vista tablet in orizzontale; anteprime dal vivo in Impostazioni > Smartphone/Tablet.
- **Impostazioni**: tolte le spiegazioni fisse e i sottotitoli delle pagine; righe dei servizi basse.
- **Pagina Fox**: cascata 110 px, chi chiama 620 px.
- **DX Cluster**: precaricate le informazioni di tutti gli spot visibili, riquadro subito aperto.
- **Telefono come telecomando** (schermi sotto 768 px): barra con frequenza, RX/TX, banda, modo e potenza; cascata e spettro; chi e' in onda con bandiera e paese; i sei messaggi Tx sempre visibili e il riquadro «In trasmissione» con la stazione chiamata; elenco dei messaggi con un tocco per chiamare; 5 spot del cluster e ultimi 3 QSO richiudibili; CQ, Abilita Tx e STOP sempre in fondo.

- **Telefono, tablet e altri PC**: niente menu Impostazioni (si cambiano dalla finestra di Aurora o da un browser sullo stesso computer).

- **Impostazioni**: tolti tutti i riquadri «Note» dalle pagine.

- **Servizi di log e Servizi online**: colonna a destra pulita: solo «Prova» con «riuscita» o «non riuscita» (il messaggio completo passando il mouse), niente «Ultimo invio: mai», le note dentro il «?» del titolo.

- **DX Cluster**: riquadro con bandiera, paese, nome e citta' anche sul nominativo DX; le informazioni degli ultimi 30 spot (DX e chi li ha fatti) si caricano in anticipo, una alla volta.


## 0.11.83 - 2026-11-03
- **«Prova» e spia** anche per eQSL (accesso senza invio), spot su PSK Reporter e DXSummit (riquadri separati), NG3K, propagazione, orologio NTP (scarto), uscite UDP (Heartbeat) e TCP (connessione).
- **Scheda DXpedition**: si apre una volta sola gia' completa (cartina creata prima del primo disegno, riquadro del paese con segnaposto uguale a quello vero, scheda rimontata per ogni stazione).
- **Pagina Fox/DXpedition**: cascata piu' bassa (150 px) ed elenco dei messaggi piu' lungo (560 px).

## 0.11.82 - 2026-11-02
- **Ricerca QRZ.com e HamQTH**: la prima ricerca senza sessione aperta bloccava il servizio per sempre («Prova in corso…», nome e citta' mai arrivati). Il lucchetto dei dati ora si lascia prima dell'accesso.

## 0.11.81 - 2026-11-02
- **Spettro sotto la cascata**: di nuovo su «Attuale» (anche nello stile WSJT-X e una volta per chi aveva «Cumulativo»): segue il segnale in tempo reale invece di restare quasi fermo.
- **Finestra CQ**: colonna del paese larga, il nome si legge intero.
- **Elenchi dei messaggi**: bandiera e paese 15 px piu' a destra.
- **Riquadro del nominativo nel DX Cluster**: tolte le righe della fonte e dei dati ridotti.

## 0.11.80 - 2026-11-02
- **Pannello Comandi**: righe compatte (proposta 1): Call e locatore su una riga, rapporto con Lookup, Gen.Msgs e Canc DX, Tx con Tx=Rx e Split, Rx con Rx=Tx e Hold Tx.
- **Display FT-2000**: barre PO e SWR a segmenti con la scala graduata (0-50-100 W, 1-1.5-2-3-∞) e il valore a fianco.
- **Elenco dei messaggi piu' veloce**: in FT8 i messaggi entrano nell'elenco a fine di ogni passata del decodificatore, senza aspettare l'ultima; nella finestra CQ bandiera e paese hanno piu' posto.
- **CQ e novita'**: ogni stazione compare una sola volta, con la chiamata piu' recente.
- **DX Cluster**: DX, bandiera e paese non piu' tagliati a sinistra.
- **DX Cluster**: la frequenza non viene piu' tagliata a sinistra.
- **Scheda DXpedition**: niente cartina scura provvisoria prima di quella vera, e il riquadro del paese ha gia' il suo posto mentre si carica.

- **DX Cluster, chi ha fatto lo spot**: passando il mouse sul nominativo nella colonna DE compare un riquadro con bandiera, paese e continente e, con le ricerche accese, nome e citta'. Le ricerche partono dopo un breve ritardo e non si ripetono.
- **Ricerca QRZ.com e HamQTH** (Impostazioni > Servizi online): nome e citta' dei nominativi da QRZ.com (utente e password; dati completi con l'abbonamento XML, ridotti senza) e da HamQTH (gratuito), usato se QRZ e' spento o non trova. Spente di base, password protette da Windows, «Prova», risultati in memoria tre giorni. Nuova rotta `GET /api/v1/callsign/{call}`.
- **QRZ.com Logbook**: campo facoltativo «Nominativo registrato su QRZ», per i QSO fatti con /P, /QRP o prefissi esteri; rimandi fra le pagine Servizi di log e Servizi online.
- **HRDLOG.NET**: invio diretto dei QSO (nominativo e codice di caricamento), con la stessa coda, i nuovi tentativi e lo stato degli altri servizi. Formato non confermato dalla documentazione ufficiale (non raggiungibile): da provare dal vivo.
- **Password e chiavi nelle Impostazioni**: non spariscono piu' appena scritte. Si salvano uscendo dal campo o con Invio (non a ogni tasto), poi il campo mostra «Salvata ••••» con «Cambia» e «Togli», e la «Prova» del riquadro parte da sola con l'esito in verde o in rosso.
- **Cascata come WSJT-X**: di fabbrica una riga ogni 0,288 s (mezzo simbolo FT8, ~52 righe per periodo di 15 s invece di ~225), 4 canali per pixel, Flatten, spettro Cumulative, linea verde di periodo; pixel netti (filtro NEAREST, nessuna interpolazione) e segnali FT8 come blocchi compatti. In Impostazioni > Cascata la scelta «Velocità della cascata» (come WSJT-X / più veloce come JTDX) e i pulsanti «Stile WSJT-X» e «Stile JTDX» che impostano tutto in un clic (quello attivo si vede selezionato). Chi aggiorna passa allo stile WSJT-X una sola volta; le modifiche fatte dopo restano.
- **Impostazioni, revisione grafica di tutte le pagine**: le etichette vanno a capo per intero invece di troncarsi a due righe o con i puntini (Generali, Filtri, Sequenza, Servizi di log, Programmi collegati, colori di Notifiche); i campi di testo cedono spazio al nome fino a una larghezza leggibile e un indirizzo gia' scritto allarga il campo; le tendine mostrano per intero la scelta («Predefinito del modello» in Radio, «Nominativo completo in Tx3» in Generali); quando nome e valore non stanno su una riga il valore scende sotto invece di uscire dalla cella. Sequenza: un solo riquadro «Note» (erano due), regole di Aurora con righe normali e l'elenco delle stazioni escluse largo. Audio: la nota sciolta sotto la pagina e' nel riquadro «Note». Programmi collegati: le informazioni (cty.dat, log letto) in un riquadro come gli altri.

## 0.11.79 - 2026-11-02
- **DX Cluster**: niente piu' striscia vuota accanto a «Modo» (si sposta il contenuto, non la cella); colonna Freq altri 5 px a sinistra.
- **Display FT-2000**: tolta la scala di sintonia sotto la frequenza.
- **Potenza della radio (PWR −/+)**: dopo il comando Aurora rilegge la potenza; se la radio non l'ha cambiata (per esempio la FT-2000 con la manopola RF PWR) lo dice invece di far credere che sia cambiata. Il log registra potenza chiesta e potenza letta.
- **Display FT-2000**: RX e TX in alto subito dopo l'ultima cifra della frequenza principale (prima coprivano il modo).
- **Aggiornamenti**: tolte le voci per chi sviluppa (repository, versioni di prova, token di lettura); restano «Controlla le nuove versioni» e ogni quante ore.
- **Programma Windows**: WebView2 non scrive piu' in stderr.log il messaggio innocuo «Failed to unregister class Chrome_WidgetWin_0. Error = 1412» a ogni chiusura.

## 0.11.78 - 2026-11-02
- **Telefono**: le bande stanno in una riga, i messaggi vanno a capo invece di finire nei «…», niente riga vuota con l'icona in testata, sfumatura che indica il menu delle pagine da scorrere.
- **Programmi collegati, riquadro Integrazioni**: al posto del menu a tendina un pulsante per ogni tipo di programma (flusso WSJT-X, multicast, ADIF su UDP, XML di N1MM) con la sua spiegazione; i testi lunghi passano nel «?».
- **Scheda DXpedition, riquadro del paese**: ora e' una mappa della regione centrata sul paese, con il mare, il reticolo, le terre vicine in grigio, il paese in verde e un punto rosso sulla DXpedition; in basso a destra un mondo in miniatura con un riquadro rosso su dove si trova. Lo zoom segue la grandezza del paese (piu' largo per Russia o Brasile, stretto per le isole piccole) e funziona anche vicino all'antimeridiano (Vanuatu, Fiji).
- **DX Cluster**: colonne Freq, DX e Paese allineate meglio, titolo «Paese» sopra le bandierine, Modo spostato a destra, UTC allineato all'ora.
- **Suggerimenti ovunque**: nella pagina Fox ogni contatore, pulsante, interruttore, riquadro e colonna spiega cosa fa passandoci sopra; suggerimenti anche sulle spie e sugli strumenti dei display della radio e sui controlli di Storico, Esporta, Mappa, Propagazione, Statistiche, cluster, DXCC e Impostazioni, in tutte e sei le lingue.
- **Display FT-2000**: RX e TX accanto alla frequenza principale; spie e riquadri spenti ben visibili; al posto del riquadro FT8/AGC (gia' mostrati altrove) la potenza della radio con i pulsanti − e +.

## 0.11.77 - 2026-11-03
- **Display FT-2000 e IC-7610**: il TUNER/ATU tenuto premuto 1 secondo avvia l'accordatura, come il tasto della radio; la pressione breve lo accende o spegne.
- **Pagina Fox**: STOP TX nello stile neon; riquadri centrali allungabili con la maniglia sotto (l'altezza si ricorda).
- **Sito**: titolo e testi con FT8, FT4, JT65 e JT9, Fox e UltraFOX, scheda CAT con SWR, TUNE e potenza (gia' pubblicato).
- **README**: etichette con il totale dei download e con le visite (visitor-badge.laobi.icu, servizio esterno scelto dal proprietario).

## 0.11.76 - 2026-11-02
- **Accordatore della radio**: accanto ad ATU il pulsante **TUNE** avvia l'accordatura automatica (Hamlib `G TUNE`; provato con Hamlib per FT-2000 e IC-7610, da verificare in aria). Mai durante una trasmissione di Aurora.
- **Potenza dalla radio**: pulsanti **PWR −** e **+** a passi del 5% (Hamlib `L RFPOWER`), con la potenza impostata in percentuale.
- **SWR nel display piccolo**: in trasmissione al posto del modo, ambra da 2 e rosso da 3.

## 0.11.75 - 2026-11-02
- **Etichetta FOX e Hound automatico**: chi manda R+rapporto o RRR non e' mai considerato una Fox (niente piu' FOX su stazioni normali che usano il messaggio doppio).

## 0.11.74 - 2026-11-02
- **Pagina Fox con un aspetto proprio, «Neon UltraFOX»**: viola e ciano su fondo scuro in ogni tema, numeri e pulsanti luminosi, bordo rosa quando si e' in onda.
- **Cascata della pagina Fox**: si alza e si abbassa trascinando la maniglia sotto (l'altezza si ricorda).

## 0.11.73 - 2026-11-02
- **Pagina Informazioni** centrata e ridisegnata (testata con logo e versione, dedica, quattro riquadri, collegamenti), con il collegamento al sito web di Aurora.
- **Sito web**: scheda «Fox e UltraFOX per le DXpedition» nelle sei lingue (gia' pubblicata).

## 0.11.72 - 2026-11-02
- **Fox**: «Abilita Tx» resta acceso al primo clic (nel modo Fox la sequenza normale non parte piu' e non lo rispegne) e il pulsante cambia subito.
- **Pagina Fox in una schermata**: numeri nella testata, poi chi chiama, QSO in corso ben in vista, in onda e coda, messaggi ricevuti; la cascata sotto a tutta larghezza, ridimensionabile trascinando l'angolo (l'altezza si ricorda).
- **Etichetta FOX e Hound automatico**: solo per i messaggi DXpedition sotto i 1000 Hz; le risposte doppie di stazioni normali non sono piu' scambiate per una Fox.

## 0.11.71 - 2026-11-02
- **Pagina Fox ridisegnata e completa**: testata con lo stato (spento, trasmissione spenta, pronto, in onda) e i comandi Fox, Abilita Tx e STOP; opzioni a pulsanti e interruttori; numeri della sessione; cascata con le barre Rx/Tx e i comandi di ricezione; messaggi ricevuti; tabella di chi chiama con SNR colorato; in onda adesso, QSO in corso con i passi e coda. Non serve piu' passare dalla pagina Stazione.
- **Sequenza**: dopo il nostro RRR il 73 del DX chiude e registra il QSO senza mandare un altro 73.
- **Scheda DXpedition**: riquadro con la forma del paese (solo il contorno).
- **Pagina Informazioni**: copyright, licenza GPL-3, assenza di garanzia e codice derivato; crediti completi in `THIRD-PARTY-NOTICES.md`.

## 0.11.70 - 2026-11-02
- **UltraFOX** (compatibile con SuperFox di WSJT-X 3.3): nella pagina Fox la casella «UltraFOX» manda tutte le stazioni del periodo in un solo segnale largo (da 750 a 2260 Hz, circa 13 s); in Hound (FT8) Aurora decodifica anche le Fox UltraFOX/SuperFox e risponde come a quelle classiche. In fase di prova; la firma digitale non e' ancora gestita.
- **Zona di trasmissione**: a QSO finito e registrato DX e messaggi si cancellano da soli appena la sequenza smette di trasmettere verso quella stazione; le chiusure (RRR/RR73/73) verso una stazione gia' a log non si ripetono piu' all'infinito (al massimo 3, o il limite scelto).
- **CAT**: se la radio o il programma che la condivide (es. Log4OM) non risponde, Aurora riprova da sola ogni 5 s finche' non si preme Scollega.
- **Scheda DXpedition**: cartina chiara (Esri) senza linee e stato in quattro riquadri (stato, giorni mancanti, sentita, ultimo spot).
- Pagina Fox: corretta la tendina «CQ verso» (le opzioni venivano rifiutate).

## 0.11.69 - 2026-11-01
- **Fox**: la pagina si apre subito (prima restava su «Il motore non ha ancora mandato lo stato Fox»); il motore manda lo stato ogni 2 s con l'interruttore letto subito. Nel menu Fox sta dopo Stazione, con la spiegazione al passaggio del mouse.
- **Scheda DXpedition**: mappa disegnata dal programma, senza la cartina National Geographic e senza tropici, equatore e circoli polari.

## 0.11.68 - 2026-11-01
- **Modo Fox classico (WSJT-X 3.3)**: nuova pagina Fox nel menu in alto. Coda dei Hound, fino a 5 stazioni nella stessa trasmissione, messaggio combinato «RR73; ...», CQ nei posti liberi, QSO a log da soli. Evento `fox` e `POST /api/v1/fox`. In fase di prova; SuperFox escluso.
- **Splash**: elenca tutti i modi (FT8, FT4, JT65, JT9).
- **Comandi**: spot DX e commento solo con lo spot acceso e il DX Cluster collegato.
- **Cascata**: pulsante «Stile WSJT-X» (righe a blocchi, Flatten, tavolozza Default, riga di inizio periodo).
- Guida: nuova sezione «Fare la Fox».

## 0.11.67 - 2026-11-01
- **Scheda della DXpedition**: la mappa e' quella della pagina Propagazione (terreno e confini veri, zona di notte, linea dal proprio QTH con la DXpedition selezionata) al posto della mappa disegnata a mano, che aveva difetti grafici.

## 0.11.66 - 2026-11-01
- **Zoom del display come una lente**: passando il mouse si apre una copia identica del display ingrandita 2 volte in larghezza e in altezza (CSS `zoom`), invece di una versione solo allargata e stirata.

## 0.11.65 - 2026-11-01
- **Scheda della DXpedition**: corretto il blocco della 0.11.64 (la scheda apriva una pagina vuota sopra a tutto). Ora la mappa prende centro e zoom prima di linee e punti, la scheda sta sopra a tutto e una rete di sicurezza la chiude se qualcosa va storto.
- **DX Cluster**: il doppio clic su uno spot FT4 o FT8 cambia anche il modo, prima della frequenza (cosi' il cambio di modo non riporta la radio sulla frequenza standard).
- **Zoom del display** il doppio di prima; **pannello QSO** con i pulsanti di trasmissione sotto la sequenza, piu' larghi e leggibili.

## 0.11.64 - 2026-11-01
- **Scheda della DXpedition**: un clic su una DXpedition apre la scheda con la mappa (linea dal proprio QTH e riquadro ingrandito sul paese), paese, continente e zone, date, note e QSL di NG3K, distanza e direzione, ultima volta sentita e «Vai su ... kHz» dall'ultimo spot del cluster. Il core da' latitudine e longitudine del paese (`/api/v1/dxcc`, da cty.dat).
- **Display con zoom**: passando il mouse sul display della radio si apre una copia piu' grande (circa 44rem) con gli stessi indicatori cliccabili.
- **Menu in alto**: solo testo, la pagina scelta sottolineata con i colori dell'aurora.
- Pannello QSO con testo piu' piccolo (i nomi entrano interi); AUTO del livello d'ingresso chiaro acceso/spento; «by IU3CYV» piu' leggibile; tendina della lingua nelle Impostazioni non piu' tagliata; con i pannelli FT-2000 e IC-7610 la disposizione del display e' spenta con la spiegazione.

## 0.11.63 - 2026-11-01
- **Pagina Log**: bandiera accanto al paese, griglia con bordi, intestazione colorata e righe alterne, Locatore staccato da Ric., pagina larga al massimo 72rem e centrata.

## 0.11.62 - 2026-11-01
- **Pannello Comandi come WSJT-X 3.3**: DX Call e locatore scrivibili (Invio prepara i messaggi senza trasmettere), Lookup su QRZ.com, rapporto da inviare scelto a mano, Hold Tx Freq, tendina del tipo di CQ (CQ, DX, continenti, POTA, SOTA, TEST), Tune e Log QSO a scelta (Impostazioni > Generali, spenti di base); ogni voce con il «?» in sei lingue. Nuove API `/api/v1/commands/dx`, `report`, `tune`, `log-qso` e interruttore `hold_tx`.
- **Pannello QSO**: sequenza in due colonne a sinistra, pulsanti che fanno trasmettere in colonna a destra, misure fisse.
- **Hound**: il Tx1 non appare piu' barrato (WSJT-X 3.3 non permette di saltarlo, `elide_tx1_not_allowed`) e il Tx6 (CQ) e' spento.
- **Righe Tx**: paese, bandiera e distanza della stazione chiamata (prima la distanza dal proprio locatore e nessun paese).
- **Bandiere**: riconosciute anche le grafie di NG3K (Gambia, Solomon Is, eSwatini...); bandiera, nominativo e paese allineati nella scheda DXCC.
- Guida: nuova sezione «Il pannello Comandi».

## 0.11.61 - 2026-11-01
- **R+rapporto subito dopo il Tx1**: se la stazione chiamata risponde direttamente con R+rapporto (MSHV, molte DXpedition, caso V26JJ) Aurora chiude con RR73 e registra, come WSJT-X 3.3 (DecodedMessageReaction.cpp); prima restava sul Tx1 come JTDX.
- **Wait and Pounce** (WSJT-X 3.3, `updateRespondTarget`, `AutoRespondPolicy.hpp`, `AutoRespondScoring.hpp`): nuovo pulsante «Wait and Pounce» tra gli interruttori del QSO; armato con Abilita Tx spento, a fine periodo risponde da solo al CQ scelto con la voce «Wait and Pounce: a quale CQ» (scheda Generali: nessuno, il primo, il più lontano, il più forte, il più debole; di fabbrica il primo), saltando le stazioni già collegate nella sessione; senza risposta entro 6,2 periodi la trasmissione si spegne; scattato, il pulsante si disarma.
- **Hound automatico**: quando il DX scelto trasmette come Fox di WSJT-X (righe «A RR73; B <FOX> -08») Hound si accende da solo, la Tx sale sopra 1000 Hz e Split si accende, con l'avviso «… lavora in Fox/Hound: Hound acceso»; se il DX risponde con R+rapporto (una stazione normale, per esempio le risposte multiple di MSHV) o si sceglie un'altra stazione Hound si spegne da solo, prima di preparare il messaggio (così «Salta Tx1» vale subito). Il pulsante Hound forza a mano finché non cambia il DX. Voce «Hound automatico» nella scheda Generali, accesa di fabbrica.
- **Hound a mano come WSJT-X**: accendendo Hound una Tx sotto 1000 Hz sale fra 1000 e 3000 Hz (`QRandomGenerator::bounded (1000, 2999)` di WSJT-X), Split si accende se era spento e un avviso dice cosa è stato fatto; in Hound una chiamata non parte mai sotto 1000 Hz. Con Hound acceso «Salta Tx1» è disattivato con la spiegazione.
- **Segnale FOX**: nella lista dei messaggi le righe delle stazioni in Fox/Hound di WSJT-X hanno l'etichetta arancione FOX e uno sfondo proprio; nel pannello Trasmissione il badge «FOX · Hound acceso» (o «FOX · accendi Hound») se il DX scelto è una Fox, altrimenti «Hound» quando è acceso; nella scheda DXpedition «Fox/Hound» accanto alla spedizione sentita trasmettere così. Le risposte multiple normali non hanno l'etichetta.
- **ALL.TXT con la banda del periodo**: i messaggi di un periodo decodificati dopo un cambio di banda si scrivono sotto la frequenza di quel periodo (frequenza di metà periodo), poi torna la riga della banda nuova.
- **Scambi di contest nel log**: lo scambio ricevuto dal DX (`579 WI`, `559 0013`, `2A EMA`, `570123 JN65AB`) entra nel QSO (`exch_rcvd`) e nei record ADIF con i campi di WSJT-X 3.2 (`STX`/`SRX`, `STX_STRING`/`SRX_STRING`, Field Day, RTTY Roundup). Il motore non fa ancora la sequenza dei contest, quindi lo scambio inviato resta vuoto.
- **Misura della decodifica FT8 su banda piena vera**: prova `banda_vera_da_wav` (WAV fuori dal repository) e numeri in `docs/analisi-decodium-decoder.md`.
- **API**: nuovi interruttori `pounce`; voci `PouncePolicy` e `HoundAuto` di `/api/v1/engine-settings`; avvisi `hound_on`, `fox_detected`, `hound_off` in `tx_alerts`; campi `exch_sent`/`exch_rcvd` del QSO.
- **Guida**: Wait and Pounce; la sezione Hound spiega che di solito Aurora accende e spegne Hound da sola.
- Tolto il pulsante «Sinc» (non collegato al motore); DXpedition piu' compatte.


## 0.11.60 - 2026-11-01
- **«Log» nel menu in alto al posto di «Storico»**: apre tutti i QSO con filtri ed esportazione ADIF; il pulsante «Esporta ADIF» sparisce dalla pagina Stazione (resta il totale dei QSO). Lo storico dei messaggi ricevuti esce dal menu.
- **Impostazioni riordinate per argomento**: il menu ha sei gruppi con titolo, Stazione (Generali, Radio, Audio, Orologio), Ricezione (Cascata, Filtri, Bande, Frequenze), Trasmissione e QSO (Sequenza, Macro TX, Programmazione), Avvisi (Notifiche, Desiderati, DXCC), Rete e log (DX Cluster, Servizi online, Servizi di log, Programmi collegati) e Sistema (Accesso, Finestre, Aggiornamenti, Informazioni). La pagina Avanzate non c'e' piu' (il vecchio indirizzo apre Filtri). La ricerca trova anche le singole voci, comprese quelle spostate.
- **Nuova pagina «Servizi di log»**: eQSL, Wavelog/Cloudlog, ClubLog, QRZ.com e LoTW, un riquadro per servizio con interruttore, campi, «Prova» e stato dell'ultimo invio; le spiegazioni sono nel «?» del titolo.
- **«Segnalazioni» diventa «Programmi collegati»**: server UDP primario, ADIF via UDP, server TCP (N1MM) e Integrazioni. Gli spot su PSK Reporter e DXSummit sono in Servizi online; registrazione del QSO e ALL.TXT in Sequenza.
- **Voci spostate dove servono**: monitoraggio Tx, cambi di frequenza Tx, limite ROS, full duplex, Wait features, verifica del Fox e Band Hopping passano da Generali a Sequenza; l'avvio della decodifica FT8 passa in Filtri (riquadro «Decodifica»).
- **Niente piu' riquadri «Non disponibili in Aurora»**: le voci di JTDX che Aurora non usa non compaiono in nessuna pagina.
- **Errori del salvataggio chiari**: quando un valore e' rifiutato compare il motivo vero accanto alla voce, con il suo nome (per esempio «Server UDP2: serve un indirizzo IP (o localhost)»), non piu' un messaggio generico in fondo alla pagina. Un valore vecchio e incoerente di un servizio (per esempio importato da JTDX) non blocca piu' il salvataggio delle altre voci: i controlli fra piu' voci valgono solo per il servizio che si sta cambiando.

## 0.11.59 - 2026-11-01
- **DX Cluster**: le DXpedition sono solo evidenziate nel colore scelto, senza l'etichetta «DXped» che tagliava il nominativo.
- **Barre Rx e Tx**: mentre si trascinano, l'etichetta con gli Hz diventa piena del colore della barra e si legge bene; al rilascio torna trasparente.
- **Display della radio piu' reattivo**: con il CAT su USB, rete o seriale da 19200 baud in su si leggono 6 valori in piu' per giro invece di 3 (PRE, ATT, AGC, NB, NR, NOTCH, VFO B...): il display si aggiorna in circa la meta' del tempo. Le seriali lente restano a uno per giro per non disturbare il PTT.

## 0.11.58 - 2026-11-01
- **DX Cluster**: gli spot delle DXpedition in onda secondo il calendario NG3K si evidenziano con l'etichetta «DXped», nel colore scelto in Impostazioni > DX Cluster (tavolozza fluo: giallo di base, verde, arancio, rosa, azzurro, viola, oppure un colore qualsiasi).
- **Riquadro CQ**: con le DXpedition affiancate il messaggio CQ si legge intero, la colonna del paese si stringe.
- **Barre Rx e Tx fluide**: trascinandole sulla cascata la barra segue subito il mouse e la frequenza va al motore al massimo ogni 80 ms (prima si aspettava la risposta del motore a ogni movimento e la barra andava a scatti).
- **Due nuovi stili del display della radio a pannello unico**: «Pannello Yaesu FT-2000» (cifre a 7 segmenti azzurre, riquadri ANT/ATT/FLT/IPO/R.FLT/AGC con valori ambra, spie PROC/TUNER/BUSY/NB/NR/NOTCH, scala di sintonia con riquadro CLAR, VFO B con S-meter a barra, riquadro modo e AGC) e «Pannello Icom IC-7610» (MAIN e SUB affiancati con S-meter ad arco, modo in riquadro azzurro, colonna ANT/P.AMP/ATT/IP+/AGC/VOX/COMP, spia TX, DUAL-W e SPLIT). In testata prendono il posto dei due blocchi alla stessa misura (40rem x 4rem); gli indicatori restano cliccabili come nel display esteso; i dati che la radio non da' restano spenti. Scelta in Impostazioni > Radio con anteprima, testi in 6 lingue.

## 0.11.57 - 2026-11-01
- **Cascata**: la riga verde di inizio periodo si puo' spegnere (Impostazioni > Cascata > «Riga di inizio periodo», accesa di base come JTDX).
- **Anteprima dal vivo della cascata nelle Impostazioni**: in Impostazioni > Cascata il pulsante «Mostra anteprima dal vivo» apre la cascata e lo spettro veri (stessi componenti della pagina Stazione, righe del motore), fissi in cima mentre si cambiano le opzioni: ogni modifica si vede subito. La scelta aperta/chiusa resta ricordata; l'anteprima si spegne del tutto (renderer e abbonamento alle righe) uscendo dalla scheda o con la finestra nascosta, e senza righe dal motore dice di accendere radio e audio.
- **Flatten sul tratto visibile** (WSJT-X v3.3.0-beta5, `widgets/plotter.cpp`, `izVisible`/`savgBins`): scala e appiattimento della cascata e dello spettro si calcolano solo sulle colonne visibili con dati, cosi' un bordo senza canali non piega la linea di base.
- **Band Hopping con il tasto destro**: clic destro sulla barra delle bande per passare subito alla voce successiva dell'elenco (nuovo comando `POST /api/v1/commands/band-hop-next`), anche col giro automatico spento; non in trasmissione.
- **Stazione Wavelog dalla tendina**: in Impostazioni > Segnalazioni il numero della stazione Wavelog/Cloudlog si sceglie da un elenco letto dal server con la chiave salvata (nuovo `POST /api/v1/qso-upload/wavelog-stations`, solo dalla rete di casa); se il server non risponde resta la casella del numero.
## 0.11.56 - 2026-11-01
- **Momento di avvio della decodifica FT8** (WSJT-X 3.3, `m_ft8DecoderStart`/`fixStop`): nuova voce «Avvio della decodifica FT8» nella scheda Generali, Presto (13,82 s), Normale (14,11 s, di fabbrica come WSJT-X) o Tardi (14,40 s); il periodo si consegna al decoder in quel momento (prima sempre a 14,2 s). FT4 e JT invariati.
- **Full duplex per i satelliti** (WSJT-X, `actionFull_Duplex_Mode`): spento (di fabbrica) il periodo in cui si e' trasmesso non si decodifica piu', come WSJT-X che spegne il monitor in trasmissione; acceso si decodifica e si mostra, ma la sequenza non reagisce a quei messaggi (`fullDuplexBlocked`).
- **Wait and Reply e Wait and Call** (WSJT-X 3.3, `processWaitReplyCall`, `planWaitReplyCall`, `WaitFeaturePolicy.hpp`): con un DX impostato e Abilita Tx spento, se il DX ti chiama il QSO riprende da solo; nuovo pulsante «Wait and Call» tra gli interruttori del QSO: quando il DX chiama CQ o chiude il suo QSO (RR73, RRR, 73) lo si chiama da soli per 6,2 periodi, poi la trasmissione si spegne se non ha risposto. Voce «Wait and Reply / Wait and Call» nella scheda Generali, accesa di fabbrica come in WSJT-X.
- **Verifica del Fox con OTP (Hound classico)** (WSJT-X 3.3, `processSFoxVerification`, `handleVerifyMsg`, `Network/FoxVerifier.cpp`): in Hound il codice `CALL.123456` del Fox si nasconde (voce «Mostra i messaggi OTP», spenta di fabbrica) e, se non e' `000000` e «Verifica in linea» e' accesa, si chiede `GET {url}/check/{CALL}/{ora ISO}/{codice}.text` (5 s, servizio di fabbrica `https://www.9dx.cc`); l'esito compare nella pagina Stazione (verde verificato, rosso non valido) e come riga «CALL verified/invalid». Il formato SuperFox (`$VERIFY$`) resta da fare.
- **Band Hopping FT8/FT4** (WSJT-X 3.3, `widgets/mainwindow_bandhopping.cpp`): voce «Band Hopping acceso» con l'elenco di bande («FT8 20m», «FT4 40m») e fino a 8 frequenze proprie in kHz; ogni due minuti (minuti pari) la radio passa alla voce successiva, mai con Abilita Tx acceso o in trasmissione. Spento di fabbrica.
- **API**: lo `status` porta `fox_verification` (`call`, `verified`); nuove voci `FT8DecoderStart`, `FullDuplex`, `WaitFeaturesEnabled`, `ShowOTP`, `OTPVerify`, `OTPUrl`, `BandHopping`, `BandHopList` di `/api/v1/engine-settings`; nuovo interruttore `wait_call`.
- **Guida**: nuovi passi su avvio della decodifica e Full duplex, Band Hopping, Wait and Reply / Wait and Call, verifica OTP del Fox, in sei lingue.

## 0.11.55 - 2026-11-01
- **Cascata: la storia resta al ridimensionamento** (come `CPlotter::resizeEvent` di WSJT-X 3.2): le righe ricevute stanno in un anello condiviso fuori dal renderer, cosi' ridimensionando la finestra, passando tra vista a finestre e a schede o spostando il pannello la cascata nuova riparte con tutte le righe gia' disegnate, comprese le righe verdi di inizio periodo.
- **Filtri dei messaggi come WSJT-X 3** (Impostazioni > Filtri, salvati da soli, «?» in sei lingue): «Mostra solo questi nominativi» (Whitelist, con prefissi JA*), «Mostra sempre questi nominativi» (Always Pass, vince sugli altri filtri), «nascondi anche i loro scambi» per le stazioni gia' collegate (Hide B4 su tutti i messaggi, non solo i CQ), «Sospendi tutti i filtri» (Bypass) e il nuovo riquadro «Evidenzia nell'elenco» per nominativi, prefissi e paesi (righe viola, come Highlight Whitelist entries e Highlight Territory). Si affiancano ai filtri per continente, paese, nominativo e ai colori di DXCC, desiderati e gia' collegati gia' presenti. Nuova voce nella Guida.
- **CAT, rifiniture dalla 3.2 di WSJT-X**: con «modo dati» il profilo DATA2 o DATA3 scelto sulla radio (USB-D2/D3, radio con piu' profili come la TS-990S) resta dopo un cambio di frequenza invece di tornare a DATA1; con lo split della radio i ruoli dei VFO restano quelli scelti (chi riceve sul VFO B trasmette sul VFO A) e non si scambiano durante il PTT, mentre il VFO di trasmissione segue l'offset Tx anche in trasmissione; dopo una lettura fallita della radio un PTT in attesa si scarta; frequenze nulle o fuori scala e offset audio oltre 6000 Hz si rifiutano prima di arrivare alla radio.
- **Hamlib 4.7.2 ufficiale** nell'installatore di Windows (prima 4.6 da JTDX): `scripts/prepara-hamlib.ps1` scarica `hamlib-w64-4.7.2.zip` dalla release ufficiale di GitHub e ne verifica lo SHA-256; `-Hamlib <cartella>` e `-SoloLocale` per usare JTDX o WSJT-X installati. 313 modelli. Dettagli in `docs/cat-radio.md`.
- **PSK Reporter**: pacchetti al massimo di 952 byte (passano anche sulle linee con pacchetti piccoli); l'ora dello spot e' quella del periodo ricevuto, con la data giusta a cavallo della mezzanotte; i messaggi dei periodi prima di un cambio di banda o di modo si segnalano con la banda e il modo di allora.
- **Wavelog/Cloudlog**: la prova controlla anche che la chiave abbia il permesso di scrittura e, se il numero della stazione manca o e' sbagliato, elenca le stazioni lette dal server.
- **ADIF**: `ADIF_VER` 3.1.8 nell'esportazione e nell'invio a eQSL; regole degli scambi di contest di WSJT-X 3.2 pronte nel registro (non ancora usate nei record).
- **Diagnostica sempre accesa** (programma Windows): nella cartella `%APPDATA%\Aurora\crash` un guardiano scrive minidump e rapporto quando il runtime o la finestra restano fermi oltre 20 s (uno per blocco), un filtro scrive minidump e rapporto delle eccezioni non gestite, ogni panic lascia un `panic-….txt` con backtrace e l'errore standard va in `stderr.log` (li' Rust scrive il motivo degli `abort`, i fast-fail c0000409). Si tengono 10 dump e 50 testi. In Impostazioni > Aggiornamenti il pulsante «Apri la cartella dei crash» (con «?» in sei lingue); API `GET /api/v1/diagnostics` e `POST /api/v1/diagnostics/crash-folder` (solo dal PC). Prova dal vivo con `AURORA_PROVA_BLOCCO=1`. Dettagli in `docs/diagnostica.md`.
- **Blocco della trasmissione da un controller UDP** (WSJT-X 3.3, tipi 17 e 18; motore proprio, solo con «Accetta richieste UDP»): un TxInhibit (18) prenota il blocco per 100-30000 ms per controller (fino a 64 seguiti uno per uno, oltre una prenotazione comune), si rinnova, scade o si rilascia con durata 0; i blocchi si sommano (basta uno). Con un blocco attivo il PTT resta spento o si spegne subito e torna quando l'ultimo scade o si rilascia. Comandi malformati o fuori limite si ignorano e si contano. Aurora manda InhibitStatus (17) all'avvio, dopo ogni Heartbeat, a ogni cambio e un ultimo «non supportato» alla chiusura. Nel pannello Tx compare «Tx bloccata da …».
- **Messaggi non rappresentabili bloccati prima del PTT** (come WSJT-X 3.2): ogni messaggio FT8/FT4 si impacchetta e si rilegge prima di trasmettere; se non arriverebbe uguale (nominativo troppo lungo o composto non standard, prefisso o suffisso, rapporto fuori scala) non parte, la sequenza si spegne e un avviso nel pannello Tx dice quale messaggio, in sei lingue.
- **Stop per ROS alto** (come WSJT-X): con il CAT Hamlib che legge il ROS, in trasmissione un valore oltre la soglia ferma subito la Tx (audio, PTT e sequenza) e mostra l'avviso con ROS e soglia. Soglia in Impostazioni > Generali > «Ferma la Tx con ROS oltre» (di fabbrica 2,5, 0 = mai, con «?» in sei lingue, salvata da sola). Potenza e ROS restano visibili nel display della radio come prima.
- **API**: lo `status` porta `tx_alerts` (elenco di avvisi `unrepresentable`, `high_swr`, `inhibited` con `detail`, `value`, `limit`); nuova voce `SWRLimit` di `/api/v1/engine-settings`.
- **Guida**: nuovo capitolo su Fox e Hound (cosa sono, come collegare una DXpedition passo per passo), in sei lingue.
- **Decodifica FT8 "a8" del corrispondente** (porting di `ft8_a8d.f90` di WSJT-X 3.3, GPL 3): con DX Call e DX Grid compilati, a fine periodo si provano sul residuo, a Rx +-10 Hz, i circa 130 messaggi che il DX puo' mandarci (RRR, RR73, 73, CQ, locatore, rapporti da -30 a +30) per correlazione con l'onda attesa; si accetta solo se i simboli attesi spiegano lo spettro (`plog`, simboli sbagliati, `sigobig` come WSJT-X). Su audio sintetico il DX a -23 dB passa da 0 a 20 decode su 20, a -24 dB da 0 a 15, a -25 dB da 0 a 7, senza falsi (anche su 50 periodi di solo rumore). Non in Hound.
- **Decodifica FT8 "a7"** (porting di `ft8_a7.f90` di WSJT-X 3.3): i decode di ogni parita' si annotano e nel periodo successivo della stessa parita' si cercano i loro seguiti (circa 206 messaggi per coppia di nominativi) per distanza dalle metriche dei bit. Su audio sintetico il seguito a -23 dB passa da 0 a 13 decode su 20, a -24 dB da 0 a 9; nessun falso su 50 periodi di solo rumore dopo una banda affollata. I messaggi trovati con a7/a8 hanno il segno `*`.
- **Decodifica FT8 multithread**: i candidati di ogni passata si provano in parallelo (rayon) e si accettano nell'ordine del singolo thread, rifacendo quelli che hanno letto uno stato poi cambiato (spettro rifatto dopo una sottrazione vicina, hash, QSO decodificato): i decode sono identici a quelli del singolo thread (verificato in prova con 2, 4 e 8 thread). Su una banda sintetica di 30 segnali, profondita' 3: 1145 ms con un thread, 726 ms con 4, 637 ms con 8.
- **Interruttori «a7/a8» e «Multithread»** nella riga di ricezione (solo FT8, accesi di base come in WSJT-X), sei lingue.

## 0.11.54 - 2026-11-01
- **Dedica ad Aurora**, la figlia dell'autore da cui prende il nome il programma: nella pagina Informazioni e nei README, in sei lingue.
- **Pagina di esportazione del log ADIF** (`#/esporta`, dal pulsante «Esporta ADIF» nella barra del pannello Log e da Statistiche): nel programma Windows «Scarica ADIF» non salvava niente, perche' un link di download nella finestra del programma non apre la scelta del file. La pagina elenca i QSO del log interno (data, ora, nominativo, banda, modo, rapporti, locatore, paese) con una casella per riga, «Seleziona tutti» e «Nessuno», ricerca per nominativo, filtri per data (dal/al), banda e modo e il conteggio dei selezionati; «Salva ADIF…» apre la finestra «Salva con nome» di Windows per scegliere cartella e nome (proposto `aurora_log_AAAAMMGG.adi`) e salva solo i QSO selezionati, con un messaggio che dice il percorso. Dal telefono o da un browser resta il download dei QSO selezionati. Se il log e' vuoto la pagina lo dice. Sei lingue, «?» su date e rapporti. L'importazione resta in Statistiche.
- **API**: nuove rotte `GET /api/v1/log/qsos` e `POST /api/v1/log/export-save` (solo dal PC); `GET /api/v1/log/export.adi` accetta `ids` (anche a intervalli, `3,7,10-25`).

- **Invio diretto dei QSO** (scheda Impostazioni > Segnalazioni, motore proprio): ogni QSO messo a log parte subito verso **Wavelog/Cloudlog** (API `index.php/api/qso` con chiave e numero della stazione), **ClubLog** (invio in tempo reale, chiave API dell'applicazione configurabile), **QRZ.com Logbook** (`ACTION=INSERT`) e **LoTW** (firma e caricamento con TQSL installato: `tqsl -d -u -a compliant -x -l <posizione> <file.adi>`, percorso cercato da solo). Ogni servizio ha interruttore (spento di fabbrica), campi, pulsante «Prova» (senza scrivere QSO dove il servizio lo permette), stato dell'ultimo invio con i QSO in coda e spiegazione «?», in sei lingue. Chiavi e password protette con DPAPI come quella di eQSL. Se la rete manca i QSO restano in una coda salvata su file (`invii-in-coda.json`) e si riprovano con attese crescenti, anche dopo un riavvio; un errore di credenziali ferma solo quel servizio finche' non si correggono. Rotta nuova `POST /api/v1/qso-upload/test`. Dettagli e limiti in `docs/integrazioni-log.md`.
- **Integrazioni UDP** (Impostazioni > Segnalazioni, nuovo riquadro «Integrazioni», sei lingue, «?» per ogni voce, salvataggio automatico): elenco di destinatari UDP, ciascuno con le sue scelte: flusso WSJT-X, Logged ADIF (12), ADIF su UDP, XML stile N1MM (`contactinfo`, porta di base 12060), unicast o **multicast** con TTL e interfaccia di uscita (piu' programmi sulla stessa porta: GridTracker, QLog, MacLoggerDX, CQRLOG, N1MM+, HRD, JTAlert). I comandi di ritorno arrivano anche dai gruppi multicast. Le variabili `AURORA_UDP_FORWARD` (oltre il primo indirizzo) e `AURORA_EXPORT_UDP` sono ora solo i valori iniziali dell'elenco.
- **Nuovi comandi UDP in ingresso** (solo con «Accetta richieste UDP»): Highlight Callsign (13) colora le righe del nominativo nella lista dei messaggi (sfondo e testo, «solo l'ultima», tolto con colori non validi); Clear (3) svuota le liste come «Cancella»; Location (11) cambia il locatore per la sessione; Configure (15) imposta modo FT8/FT4, frequenza Rx, DX call e locatore e genera i messaggi; Switch Configuration (14) si ignora con una riga di log. Nuovi eventi WebSocket `highlight_callsign` e `clear_decodes`.
- **QSO Logged (5)** con i campi di WSJT-X 2.x in coda: Exchange sent, Exchange received, ADIF Propagation mode (vuoti).

## 0.11.53 - 2026-11-01
- **Display a doppio VFO**: con il tema chiaro il blocco unico mostrava ancora la cornice del display; ora e' un solo schermo continuo.

## 0.11.52 - 2026-11-01
- **Tasto destro sulla cascata = frequenza Tx**, come in JTDX: il sinistro sposta la barra Rx, il destro la Tx, tenendo premuto la barra segue il mouse. La Tx si sposta anche durante la trasmissione: il messaggio in corso si rimodula subito alla nuova frequenza (con «cambi di frequenza Tx durante la trasmissione» acceso, come di fabbrica).
- **Display della radio in due disposizioni** (Impostazioni > Radio > «Disposizione in testata»): blocco unico a doppio VFO come una FT-2000 (VFO A grande a sinistra, VFO B e indicatori a destra in un solo schermo continuo, senza separatori, scelta di fabbrica) oppure due blocchi uguali affiancati. Il display esteso torna in alto a destra accanto al display e non occupa piu' la riga dei controlli.
- **Guida aggiornata** con le funzioni dalla 0.11.41 alla 0.11.51, in sei lingue.

## 0.11.51 - 2026-11-01
- **Cascata di nuovo visibile**: con la 0.11.50 restava nera perche' l'interfaccia scartava le righe del nuovo spettro (6827 canali, il limite era 4096); ora le accetta fino a 8192 come il core.
- **Log interno nel pannello Log**: senza log esterno collegato (`AURORA_LOG4OM_DB`) il pannello mostra il log di Aurora, con paese, rapporti e totale; il titolo del pannello e' ora «Log».
- **Totale dei QSO ed esportazione ADIF nella barra del pannello Log**: non coprono piu' la tabella.
- **Sito**: pubblicato dal ramo `gh-pages` (le modifiche a `main` non fanno piu' partire distribuzioni che si accavallano). Ricerca delle integrazioni con altri programmi di log in `docs/integrazioni-log.md`.

## 0.11.50 - 2026-11-01
- **Cascata e spettro come il Wide Graph di JTDX** (letto con REA in `jtdx.exe` e nei sorgenti GPL): i segnali FT8 non sono piu' blob larghi e saturi ma righe sottili e leggibili. Causa: la finestra era di 0,68 s (Hann) contro i 0,16 s di un simbolo FT8, quindi ogni riga mescolava 4 toni, in piu' un massimo su piu' canali e una scala dei colori di 5,7 livelli per dB. Ora il core calcola lo spettro di `symspec.f90` (finestra gaussiana di 0,144 s, canali da 0,73 Hz, 6827 canali da 0 a 5000 Hz) e l'interfaccia lo disegna con le stesse formule: canali per pixel, N Avg, Scale (mediana), Flatten, indice di colore `10*Gain*y + 10*Zero + 40` sulla tavolozza da 256 colori. Nuova scheda **Impostazioni > Cascata** (6 lingue, «?» per ogni voce, valori di fabbrica e limiti di JTDX, ricordata al riavvio, applicata subito): Bins/Pixel (5), Start, N Avg, tavolozza (le 30 di JTDX + una tua), Gain, Zero, Scale, Flatten, grafico dello spettro sotto la cascata (Spec % 30, Current/Cumulative, Gain e Zero), Bars e Freq. Barre Rx/Tx larghe come in JTDX (FT8 43,75 Hz, FT4 62,5 Hz, JT65 177,65 Hz, JT9 15,6 Hz) e solo bordi, due linee bianche che seguono il mouse, finestra del Filtro asimmetrica (FT8 -60/+110 Hz, Hound -290/+340, FT4 -95/+179), riga verde a ogni inizio di periodo. Analisi in `docs/analisi-jtdx-reverse-rea.md`. Da provare dal vivo: aspetto dei segnali e velocita' (N Avg 4-5 = velocita' di JTDX); non fatto il timestamp nella cascata.
- **Display esteso cliccabile**: PRE, ATT, AGC, NB, NR, NOTCH, ATU, RIT, XIT e il VFO in uso sono ora pulsanti che cambiano l'impostazione sulla radio via CAT (Hamlib). NB, NR, NOTCH e ATU si invertono; PRE e ATT passano da spento ai valori che la radio accetta (10, 20 dB; per ATT anche 6, 12, 18) e tornano a spento; AGC cicla auto, fast, medium, slow, spento; VFO passa all'altro (A e B, Main e Sub); RIT e XIT si azzerano. I valori che la radio rifiuta vengono saltati; dopo il comando il dato si rilegge subito. Mai in trasmissione, solo dal PC; con OmniRig dice che non e' supportato. Nuova rotta `POST /api/v1/cat/extra`. Spiegazione di ogni clic nel suggerimento, in sei lingue; il display in alto resta senza popup.
- **Sito web e README**: pagina web promozionale in sei lingue (`docs/index.html`, GitHub Pages); il README su GitHub e' in inglese con le altre lingue (`README.it.md`, `.de`, `.fr`, `.es`, `.pt`) e un link diretto che scarica sempre l'ultima versione (`Aurora-Setup.exe` in ogni release).
- **Novita'**: ora le ultime 40 voci. **Librerie**: compilatore Rust 1.99.1 e librerie aggiornate.

## 0.11.49 - 2026-11-01
- **Tutte le impostazioni si salvano da sole**: niente piu' «Applica» o «Salva». Radio (CAT), Audio, Frequenze, Programmazione, Accesso e le impostazioni del motore si applicano dopo una breve pausa e uscendo dalla pagina; «Leggi anche gli altri dati della radio» e «Collega la radio all'avvio» si salvano subito (prima uscendo dalla pagina la spunta si perdeva).

## 0.11.48 - 2026-11-01
- **Pagina Novità** (pulsante dopo la Guida): le ultime 20 funzioni aggiunte, modificate o corrette, a linea del tempo per versione, con schede colorate (nuovo, modificato, corretto) e data e ora del rilascio nell'ora del dispositivo, in sei lingue. L'elenco sta in `app/src/lib/novita.ts` e una prova controlla che la voce piu' recente sia della versione in uso.
- **Display della radio senza popup**: passandoci sopra o cliccando non si apre piu' niente.
- **Niente menu del tasto destro del browser** (Indietro, Ricarica, Ispeziona...): resta solo nei campi di testo, per copia e incolla; il tasto destro sulle righe dei messaggi (coda) funziona come prima.
- **Esporta ADIF piu' facile da trovare**: il riquadro «Log interno di Aurora» della pagina Statistiche e' aperto di base (Scarica ADIF e Importa).
- **Messaggi toast personalizzabili** (Impostazioni > Notifiche, riquadro «Messaggi toast»): quali tipi mostrare (gli errori sempre), quanti secondi restano, posizione (in alto al centro, in alto a destra, in basso) e dimensione, con il tasto «Prova i messaggi».
- **Messaggi toast immediati**: l'avviso compare subito al clic, senza aspettare la risposta del motore; se il comando poi fallisce diventa un errore.
- **CQ e novita' diviso esattamente a meta'**: a sinistra i CQ, a destra le DXpedition; il titolo «DXpedition» sta nella barra del pannello, nella meta' destra, con lo stesso stile di «CQ e novita'». Le DXpedition hanno schede colorate per stato (in onda verde, in arrivo blu, finite grigie, sentita adesso arancio), bandiera e pastiglia con la data.
- **Doppio clic su una stazione**: la risposta parte per prima e subito dopo si accende Abilita Tx (prima le due richieste partivano insieme e Abilita Tx poteva arrivare a stazione ancora non scelta); se non si accende, l'errore si vede.
- **Pastiglia RX/TX piu' piccola**: TX sta nello stesso posto e della stessa misura di RX, senza la scritta STOP; un clic su TX ferma la trasmissione.
- **Impostazioni piu' compatte e ordinate**: la casella di spunta sta subito prima del suo testo (prima era all'altro capo della cella); lingua e tema in un solo riquadro «Aspetto»; tabelle corte (frequenze, programmazione, notifiche) a larghezza contenuta; macro in griglia; i riquadri bassi salgono accanto a quelli alti.
- **Stazione, testata**: modi, bande e controlli di ricezione stretti uno sotto l'altro a sinistra, display piu' basso a destra; il display esteso ha un'area fissa a due righe con tutti i pulsanti (PRE, ATT, AGC, NB, NR...) e senza il doppione dello S-meter e della potenza; se le voci sono accese ma i dati extra della radio sono spenti, lo dice.
- **Radio, riquadro Collegamento**: le caselle hanno la larghezza che serve; larghe per sistema di controllo, modello e porta (il testo si legge intero), strette per bit di dati, bit di stop, velocita' e indirizzo CI-V; il tutto su due righe.

## 0.11.47 - 2026-11-01
- **Tutta la radio nella scheda Radio**: dal CAT al display, anche «Display esteso: cosa mostrare» e la scelta dello stile del display sono ora in Impostazioni > Radio (non piu' in Generali).
- **Testata compatta e a misura fissa**: righe di modi, bande e pulsanti vicine; il display e' meno alto e il display esteso ha altezza fissa (quello che non entra scorre dentro il riquadro), cosi' la pagina non si allunga.
- **Spiegazioni dei «?» di nuovo visibili**: la nuvoletta restava tagliata dentro l'etichetta; ora compare sopra a tutto, centrata sul «?», passandoci sopra col mouse (un clic la tiene aperta).

## 0.11.46 - 2026-11-01
- **Display esteso della radio**: sotto il display in alto secondo VFO (piu' piccolo), strumenti, PRE/ATT, AGC, NB/NR/notch, guadagni, RIT/XIT, ATU e VFO in uso. Ogni voce si accende in Impostazioni > Generali > «Display esteso: cosa mostrare», con la spiegazione; i dati in piu' si leggono con «Leggi anche gli altri dati della radio» (scheda Radio, CAT).
- DXpedition: il pannello non resta piu' su «Scarico il calendario...».
- Trasmissione: la riga del DX con Tx/Rx resta dentro il riquadro.

## 0.11.45 - 2026-11-01
- **DXpedition**: calendario NG3K (Impostazioni > Servizi online, spento di base); il pannello «CQ e novita'» si divide: CQ a sinistra, DXpedition a destra (in onda, sentite adesso in cima, in arrivo, storico da scorrere).
- **STOP**: niente pulsante a parte; in onda la pastiglia rossa TX e' anche lo STOP.
- **Notifiche**: stile «pillola aurora»; nessuna notifica a ogni spostamento delle barre Rx/Tx; il doppio clic dice «Rispondo a NOMINATIVO» e l'avviso sui messaggi non CQ e' separato e chiaro.
- **DX Cluster**: frequenza come testo normale, senza pillola gialla.
- Motore: lettura dei dati in piu' della radio (preamp, ATT, AGC, NB/NR, guadagni, RIT/XIT, secondo VFO) pronta ma spenta: il display esteso arriva nella prossima versione.

## 0.11.44 - 2026-11-01
- **Km e azimut** anche sui messaggi senza locatore, col locatore gia' mandato da quella stazione.
- **STOP** nel pannello Trasmissione, accanto a RX/TX.
- **Notifiche** piu' evidenti: piu' in basso, colore pieno, quasi opache.
- **Display della testata** con la larghezza di prima ma piu' alto.
- **Installatore**: chiude anche i rigctld orfani di Aurora e riprova finche' la cartella hamlib si libera (niente piu' «libhamlib-4.dll» bloccata).

## 0.11.43 - 2026-11-01
- **Cascata fedele al filtro della radio**: Aurora legge col CAT (Hamlib) la larghezza del filtro e la cascata mostra quell'ampiezza, fino a 5000 Hz (0-3000 Hz se la radio non la dice).
- **Coda sempre visibile**: nel pannello Trasmissione, sotto il DX, «In coda» con pallini blu numerati e nominativi.
- **rigctld orfano**: se la porta di rigctld e' occupata da un rigctld rimasto dopo un crash, Aurora lo chiude da sola e riprova.
- **Impostazioni**: pagina Informazioni (logo, versione, autore, licenza, collegamenti); spiegazione «?» su tutte le voci di Notifiche, sugli interruttori QSO e sulle preferenze dello schermo.
- Display della radio piu' largo con lo STOP accanto; avvisi sonori e volume nella testata accanto alla lingua; Tx/Rx a destra uno sotto l'altro; meno spazio tra modo/bande e pulsanti.
- DX Cluster con frequenza come testo e intestazioni in linea; log con data senza anno e colonne strette.

## 0.11.42 - 2026-11-01
- **Trasmissione**: RX verde / TX rosso lampeggiante spostato accanto al blocco del DX, come pastiglia ben visibile.
- **DX Cluster**: frequenza piu' stretta, piu' spazio al paese; intestazioni «Paese» e «UTC» allineate.
- **Elenco messaggi**: colonna km fissa (4,3rem) e colonna paese fissa sul nome DXCC piu' lungo; lo spazio avanzato va ai nominativi.
- **Log Log4OM**: data e rapporti piu' compatti, paese leggibile.
- Impostazioni: tolto il doppione di avvisi sonori e volume (il volume resta in «Suoni»).

## 0.11.41 - 2026-11-01
- **Impostazioni riordinate**: barra laterale con ricerca, pagine compatte e un «?» con la spiegazione di ogni voce (anche quelle del motore), in 6 lingue.
- **Coda**: nell'elenco un pallino blu col numero del posto al posto dell'etichetta grande.
- **Notifiche toast** in alto: vetro traslucido colorato per tipo, entrata e uscita animate.
- **Barra in alto**: modo a tendina e bande a pillole piccole.
- **Stato RX/TX**: tolta la striscia «In ascolto / Tx abilitato»; accanto al periodo di trasmissione RX verde e TX rosso lampeggiante.
- **Icone**: avvisi sonori (altoparlante con il volume accanto), tema chiaro/scuro e lingua.
- Intestazione: «by IU3CYV» sotto AURORA.

## 0.11.40 - 2026-10-31
- **Guida riscritta**: 8 capitoli con indice, ricerca e passi pratici numerati, in 6 lingue; i nomi di schede e pulsanti si prendono dall'interfaccia (`app/src/i18n/guide.ts`).
- **Statistiche riorganizzate**: numeri in alto con le barre di avanzamento, bande e scheda DXCC affiancate, paesi mancanti e log ADIF a richiesta.
- **Orologio**: tolte le pillole «In linea» e orologio/DT; un avviso compare solo se l'ora e' fuori tolleranza o non verificata da piu' di un giorno (anche tra un avvio e l'altro), e porta alle impostazioni dell'orologio. Nuova impostazione «Aggiorna l'ora all'avvio di Aurora».

## 0.11.39 - 2026-10-31
- **Propagazione**: «la piu' lontana» anche con il nome del paese.

## 0.11.38 - 2026-10-31
- **Due VFO per i programmi che condividono la radio**: con la condivisione accesa rigctld parte con `--vfo`, come chiede Log4OM con «VFO MODE»; Aurora se ne accorge (`\chk_vfo`) e indica il VFO nei suoi comandi. Prima Log4OM perdeva il primo VFO.
- **Propagazione**: «la piu' lontana» con chi mi ha ricevuto, bandierina e orario; condizioni per banda con la parola intera sotto le barrette (non si taglia piu').

## 0.11.37 - 2026-10-31
- **Propagazione**: stazioni ricevute in al massimo 4 colonne di uguale lunghezza, senza scorrimenti interni che tagliavano la distanza; condizioni per banda leggibili nella barra stretta (la condizione di adesso con un velo di colore).

## 0.11.36 - 2026-10-31
- **Il volume di Windows segue sempre il cursore Pwr**: all'avvio si applicava il livello di fabbrica (50 %) prima di quello salvato, e cursore e scheda non coincidevano. Ora il livello salvato arriva subito alla scheda e si riapplica prima di ogni trasmissione.

## 0.11.35 - 2026-10-31
- **Cursore Pwr = volume di Windows dell'uscita verso la radio**: prima era un'attenuazione del segnale generato (come JTDX), che poteva solo abbassare; il segnale ora resta pieno e il livello lo da' il volume della scheda.
- **S-meter e potenza non spariscono piu'**: un errore momentaneo della radio (-1, frequente con la FT-2000 e con altri programmi sulla porta) toglieva il misuratore per tutta la sessione; ora si abbandona solo dopo 5 errori di fila.

## 0.11.34 - 2026-10-31
- **Radio via Hamlib che "spariva" al riavvio**: il programma Windows imponeva OmniRig trovando JTDX; ora vince la scelta fatta nella pagina della radio. L'elenco dei modelli si legge anche da rigctld se manca rigctl.
- **Installatore**: chiude Aurora e il suo rigctld finche' non sono spariti (prima la DLL di Hamlib restava bloccata: «Errore nell'apertura del file in scrittura: libhamlib-4.dll»).
- **Misuratori dalla radio**: in trasmissione la potenza compare sempre (il CAT sa subito che si trasmette); S-meter e potenza con l'inerzia della radio (salita immediata, discesa lenta).
- Pagina della radio: i modelli trovati compaiono sotto la ricerca, la porta si sceglie da un menu.

## 0.11.33 - 2026-10-31
- **AGCc funziona**: compensazione AGC portata da JTDX (`agccft8` e il ramo `lagcc` di `sync8`) e migliorata. Quando l'AGC della radio cambia il guadagno (una stazione forte che parte o finisce), quei tratti tornano al livello del resto del periodo. Misura tutto il periodo e non solo i bordi, non dipende dal volume d'ingresso e compensa il salto intero. Sul banco di prova, con l'AGC che pompa, a -21 dB da 9 a 18 decodifiche su 20; nessun peggioramento sull'audio senza sbalzi. Solo FT8.
- **Cancella** svuota anche l'elenco delle decodifiche e le righe Tx.

## 0.11.32 - 2026-10-31
- **Programma "sordo" con il Filtro acceso**: il Filtro decodifica solo ±60 Hz attorno a Rx (±290 in Hound). Ora la cascata si scurisce fuori dalla finestra e accanto al pulsante compare un avviso. **AGCc** con il motore proprio non fa niente (la compensazione AGC di JTDX non c'e' ancora): disabilitato.
- **Linguetta viola corretta davvero**: con la sequenza automatica lo stato non portava il testo in onda e la pagina non registrava i Tx: la risposta della stazione chiamata appariva rossa. Ora il motore pubblica il messaggio davvero trasmesso.
- **Suono**: la risposta alla mia chiamata suona sempre, anche da una stazione che aveva gia' fatto suonare altro; la stessa riga ripetuta tace.
- **Doppio clic su R+rapporto** di una stazione diversa dal DX in corso: si resta su RR73, non si torna al rapporto.
- **AutoTX** accende anche Abilita Tx; a QSO finito il CQ automatico riparte solo con AutoTX acceso (scelte diverse da JTDX).
- **Gia' lavorata** segnata in ogni messaggio della stazione, non solo nei CQ.
- Sigla «in coda» solo sull'ultima riga della stazione e piu' larga; pillola dell'orologio leggibile sul tema chiaro.

## 0.11.31 - 2026-10-31
- **Propagazione riorganizzata**: sole, indici, condizioni per banda e statistiche di ricezione ora in un'unica barra stretta a sinistra; mappa piu' corta a destra, con la lista delle stazioni ricevute subito sotto invece che in una sezione separata piu' in basso.

## 0.11.30 - 2026-10-31
- **Quadratini della mappa visibili di nuovo**: l'opacita' bassa (12%-50%) introdotta per togliere l'effetto scacchiera li aveva resi quasi invisibili sullo sfondo reale. Alzata a 35%-70%.
- **Tabella "Chi mi ha ricevuto" ordinata e piu' ricca**: dalla stazione piu' lontana alla piu' vicina, bandierina del paese accanto al nominativo, distanza in km o miglia secondo le preferenze, divisa in piu' colonne affiancate (una tabella ogni 14 righe) per vederne il piu' possibile senza scorrere.

## 0.11.29 - 2026-10-31
- **Scheda Propagazione compatta davvero**: i riquadri dei fatti (raggi X, macchie solari...) e le pillole delle condizioni per banda erano grandi come pulsanti (padding, raggi e font da elemento dominante), non solo i quadranti gia' sistemati nella 0.11.28. Ridotti insieme: matrice delle bande stretta a 28rem invece di 46rem, font e padding dimezzati.

## 0.11.28 - 2026-10-31
- **Quadranti del sole molto piu' piccoli**: erano larghi fino a 46rem (circa 245px l'uno), un elemento dominante della pagina Propagazione invece di un'icona. Ridotti a 20rem (circa 105px l'uno).

## 0.11.27 - 2026-10-31
- **Cronologia tra periodi FT8**: un CQ debole, una chiamata diretta a te o il segnale del canale QSO che non decodificano da soli ora si sommano (in potenza o in ampiezza, come JTDX) con il periodo precedente della stessa parita' se si ripetono li' entro 2 Hz e 0,05 s. E' il meccanismo con cui JTDX cattura i segnali deboli che si ripetono e che Aurora non aveva ancora: sorgente pubblico di JTDX letto alla lettera (`docs/analisi-jtdx-reverse-rea.md`), provato con un CQ che non decodifica da solo ma decodifica sommato al periodo successivo. Restano fuori la ridecodifica col messaggio del periodo prima e il decoder dedicato del canale QSO (`ft8s`): voci successive della stessa analisi.

## 0.11.26 - 2026-10-31
- **Motore FT8 a profondita' 3**: il motore dal vivo restava sulla profondita' 2 di JTDX (6 passate); la profondita' 3 (9 passate, soglia di sincronismo piu' bassa a rotazione, seconda lettura dei simboli a tempo invertito) era gia' scritta e provata ma mai usata. Ora e' quella in uso: decodifica i segnali piu' deboli, a costo di piu' CPU per periodo.
- **Linguetta viola/rossa corretta**: la stazione DX in corso diventava viola su ogni suo messaggio, compreso il primo con cui mi aveva chiamato lei per prima, appena ci rispondevo (es. doppio clic). Ora resta rossa finche' non le trasmetto davvero qualcosa.
- **Quadratini della mappa meno invasivi**: tolto il bordo scuro delle griglie lavorate (dava un effetto a scacchiera) e abbassata l'opacita' (12%-50% invece di 25%-85%).

## 0.11.25 - 2026-10-26
- **Pulsanti JT65 e JT9 che si accendono**: il pulsante del modo in uso non aveva uno sfondo (mancavano i loro colori: ora JT65 verde e JT9 rosa), quindi sembrava che il clic non facesse niente.
- **Barra del periodo a 60 secondi in JT65 e JT9** (prima contava fino a 15) e, con la pagina vuota, un testo che dice che in JT65 e JT9 si decodifica a fine minuto e che dopo il cambio di modo servono da uno a due minuti (serve un minuto intero dall'inizio: tornando a FT8 dopo 60 s non si e' ancora visto niente).
- **JT65+JT9 insieme**: nuovo interruttore «JT65+JT9» tra i pulsanti di ricezione; in uno dei due modi JT decodifica nello stesso minuto anche l'altro (in `ALL.TXT` ognuno con il suo segno), la trasmissione resta nel modo scelto.
- **JT9**: sottrazione dei segnali decodificati (`subtract9`) e piu' passate; **JT65**: segue anche la deriva di frequenza (da -3 a +3 Hz sul messaggio, `afc65b`), piu' passate dopo la sottrazione, e un messaggio di testo libero si accetta solo se esce dalla decisione dura (JTDX lo mostra con un marcatore; qui si evitano i messaggi inventati vicino ai segnali forti).
- **Hound con salti di frequenza** (`m_houndTXfreqJumps` di JTDX, letto in `mainwindow.cpp`): con Split acceso, una frequenza che non sia una comune dell'FT8 e la ricezione tra 200 e 999 Hz, il primo R+rapporto va sulla frequenza della spedizione e i successivi 300 Hz piu' su (piu' giu' sopra i 600 Hz); a QSO perso si torna alla frequenza da cui si chiamava.
- Letti con REA e con i sorgenti di JTDX (`jt65_decode.f90`, `decode65a.f90`, `afc65b.f90`, `jt9_decode.f90`): il decoder JT65 di JTDX e' molto piu' ricco di quello di WSJT-X (ipotesi dinamiche, controllo dei nominativi, criteri sul ritardo); portato solo quanto sopra, il resto in `docs/2026-10-26-jt65-jt9.md`.

## 0.11.24 - 2026-10-26
- **JT65 e JT9 nel motore proprio**: nel selettore dei modi FT8 / FT4 / **JT65** / **JT9**. Il motore decodifica il minuto intero (JT65 con sottrazione dei segnali gia' decodificati, JT9 con decodificatore di Fano), trasmette (la risposta a un CQ parte nel minuto opposto, il tono piu' basso e' la frequenza Tx), chiude con RRR (RR73 non esiste in quei modi), scrive `ALL.TXT` con `#` (JT65) e `@` (JT9) e registra il QSO con il modo giusto. Il cambio di modo porta la radio sulle frequenze di JT65 e JT9 di JTDX (14,076 e 14,078 MHz su 20 m, ...), lette con REA da `jtdx.exe`; una tabella delle frequenze salvata prima le riceve senza perdere le proprie righe. Prove: la risposta trasmessa si rilegge con il ricevitore, tre minuti di audio nel motore vivo escono sul bus. Cose ancora indietro rispetto a JTDX (afc, avg65, dynhint, JT65+JT9 insieme, sottomodi) in `docs/2026-10-26-jt65-jt9.md`.
- **SWL come JTDX**: oltre alla finestra e alle soglie, la quarta lettura (`llrd`), la prima lettura con `llra` anche alla prima passata e nessun controllo sui rapporti dei toni dei tipi a priori 1 e 2 (letto in `ft8b.f90` dei sorgenti di JTDX).
- **«Filtro» e Hound**: il pulsante Filtro restringe davvero la ricerca a +-60 Hz attorno alla frequenza di ricezione (+-290 Hz con Hound). Spento di fabbrica come in JTDX: prima il pulsante risultava acceso ma non faceva niente, e quello stato ricordato non si ripristina.
- **Cambio frequenza e S-meter piu' pronti**: lo stato (frequenza, S-meter, trasmissione) si pubblica quattro volte al secondo invece di una, e la frequenza della radio si rilegge ogni quarto di secondo con il CAT (prima ogni 3 s); con OmniRig l'intervallo si adegua al costo della lettura.
- **«IN CODA» non copre piu' il nominativo**: la sigla porta il posto in coda («IN CODA 1») e sta nella colonna delle etichette (accanto al paese se la riga ha gia' un'etichetta), mai sopra il testo del messaggio.
- **«Canc DX» ferma subito la trasmissione**: oltre a liberare la stazione, ferma audio e PTT e scarta il messaggio gia' consegnato alla catena (prima la risposta alla stazione cancellata partiva lo stesso); con una coda si passa alla prossima stazione al primo periodo utile.
- Clippy: tipo con nome per una prova dell'uscita audio.

## 0.11.23 - 2026-10-26
- **Coda delle stazioni che chiamano**: tasto destro su una riga della finestra Attivita' di banda mette la stazione in coda; a QSO registrato (e a fine della trasmissione di chiusura RR73/73) Aurora risponde alla prima della coda, con l'ultimo messaggio che ha mandato. Senza un QSO in corso il tasto destro risponde subito (come il doppio clic); di nuovo sulla stessa la toglie. Fino a 8 stazioni, una stazione sparita da 10 minuti si salta, STOP TX, cambio di banda e cambio di modo svuotano la coda. La riga in coda ha la sigla «IN CODA» e una barra blu. Solo motore proprio (con JTDX decide JTDX). `POST /api/v1/commands/queue-reply`.
- **«Risp. a tutti»** (nuovo interruttore nel riquadro QSO, accanto a «1 QSO», e nelle impostazioni della Sequenza): ogni stazione che mi chiama direttamente va in coda da sola (non i CQ, non le chiusure RR73/73, non il DX in corso, non i doppioni; con «Risp B4» spento nemmeno i gia' collegati in sessione). Spento di fabbrica.
- **Chi mi ha risposto**: l'etichetta del suo nominativo e la linguetta a destra diventano viola con il tooltip «Ti ha risposto» (prima era verde solo se avevo trasmesso a lui da poco); la linguetta rossa resta solo per chi mi chiama per primo. La stazione che sto lavorando e che mi scrive e' sempre una risposta.
- **Hound e modo SWL nel motore proprio**: Hound non trasmette CQ e usa la logica di chiusura della spedizione; SWL allarga la finestra di ricerca del ritardo (+-86 passi invece di +-62, picco da -74 a 101, vicini a meno di 3 Hz), usa le soglie del sincronismo della soglia bassa, sottrae anche alla terza passata di un ciclo da 3 e fa sempre la lettura a tempo invertito (valori letti con REA in `jtdxjt9.exe`). La quarta sottopassata di SWL non e' portata.
- **Crate `jt` (JT65 e JT9), non ancora nel programma**: messaggi a 72 bit, Reed-Solomon, trasmissione e ricezione di JT65, trasmissione e ricezione di JT9 con decodificatore di Fano; i vettori della guida di WSJT-X coincidono simbolo per simbolo e la tabella delle metriche di JT9 e' uguale a quella di `jtdxjt9.exe` (REA). Stato e cose mancanti in `docs/2026-10-26-jt65-jt9.md`.

## 0.11.22 - 2026-10-26
- **Novita' DXCC e zone con banda sconosciuta**: con «Banda» e «Banda+Modo» accese e la banda non nota, il modo si controlla ancora (prima un paese nuovo solo in quel modo non si illuminava). Prove per zone CQ/ITU, locatore, nominativo e per «solo modo».
- **Diagnostica del programma Windows**: i panic finiscono nel log con il thread e il punto; ogni 10 minuti (ogni minuto se troppo alte) una riga con memoria privata, maniglie, oggetti USER e GDI del processo, per capire arresti e consumi.
- **Notifiche, «Colori e anteprima»** va a capo sugli schermi stretti (sotto 640 px) invece di uscire dalla cella.
- Immagini dell'installatore rigenerate con la versione giusta.

## 0.11.21 - 2026-10-25
- **«DXCC BANDA» (e zone CQ/ITU su banda) corretta**: un paese gia' collegato su quella banda, in qualunque modo (anche RTTY, SSB, PSK31) e con qualunque nominativo, non e' piu' «nuovo su banda»; prima, con le caselle «Banda» e «Banda+Modo» accese, una stazione slovacca in FT8 su 20 m si illuminava anche avendo gia' la Slovacchia su 20 m in altri modi. Locatore, prefisso e nominativo restano come in JTDX.
- **Scheda Audio**: le tendine di ingresso e uscita sono a tutta larghezza, il nome del dispositivo si legge intero.
- **Notifiche, «Colori e anteprima» compatta**: ogni voce occupa un solo rigo (nome, suono, prova, anteprima e colore).

## 0.11.20 - 2026-10-25
- **Barra in alto fissa**: i pulsanti accanto al logo restano fermi quando si scorre la pagina (un vecchio stile li rimetteva in flusso).

## 0.11.19 - 2026-10-25
- **Scheda Audio sul layout comune** a riquadri (Ingresso, Uscita, File audio, Applica).
- **Regione IARU funzionante** (Impostazioni -> Generali): la tabella delle frequenze e' ora quella iniziale di JTDX per FT8 e FT4 (letta con REA da `jtdx.exe`), con la regione e la riga predefinita di ogni frequenza; la regione scelta decide quali righe valgono (in regione 1 i 160 m vanno su 1,810 MHz, in regione 3 gli 80 m in FT4 su 3,568 MHz; con «Tutte» e regione 2 resta tutto com'era). Vale subito per cambio di banda, cambio di modo (come JTDX: resta sulla frequenza se e' gia' una riga del nuovo modo) e programmazione. Scheda Frequenze con regione e riga predefinita, righe nascoste attenuate e tasto «Frequenze iniziali di JTDX»; il valore iniziale si legge dal `JTDX.ini`.
- **«Generazione dei messaggi per nominativi composti di tipo 2»** (Impostazioni -> Generali): ora si sceglie, si salva e si legge dal `JTDX.ini`. Come in JTDX (verificato nell'eseguibile) riguarda solo JT65, JT9 e T10: in FT8 e FT4 non cambia nessun messaggio, e la pagina lo dice sotto la voce.

## 0.11.18 - 2026-10-25
- **«CQ e novità» personalizzabile** (Impostazioni -> Filtri): scegli i tipi di messaggio elencati, le sole stazioni da elencare (JA*, EA8AA...), quelle da non elencare mai e il numero massimo di righe; le scelte restano al riavvio.
- **Suoni una volta sola per indicativo**: una stazione fa suonare una notifica la prima volta che entra nelle regole, poi mai piu' (anche se ritrasmette o cambia funzione); una stazione nuova suona di nuovo.
- **Pannello Comandi compatto**: tutto in un unico flusso, controlli piu' piccoli e spazi minimi.
- **Attivita' di banda**: la linea verticale prima del blocco etichette e' sottile e uguale anche nelle righe senza etichetta.

## 0.11.17 - 2026-10-25
- **Suoni una volta sola per stazione**: una stazione che ha gia' fatto suonare una funzione non la fa suonare di nuovo per 10 minuti, anche se ritrasmette.
- **QSO gia' lavorati** barrati con una linea unica da bordo a bordo, anche negli spazi vuoti; linee verticali delle colonne a colore pieno, uguali su tutte le righe.
- **Pulsante «Installa ora»** anche nella scheda Impostazioni -> Aggiornamenti.
- **All'avvio si apre sempre la pagina Stazione.**
- Al posto del titolo «Stazione DX» c'e' l'etichetta gialla con nominativo e paese; Tx e Rx sulla riga del nominativo.

## 0.11.16 - 2026-10-25
- **PSK Reporter e DXSummit accesi di base** (scelta del proprietario; si spengono dalla scheda Segnalazioni). **Pulsante «Spot DX»** nel riquadro DX della pagina Stazione: invia lo spot a DXSummit come JTDX (frequenza dial + Rx, commento con modo e testo), senza bloccare il motore e senza ripetere lo stesso DX per 5 minuti.
- **QSO messo a log**: tutta la riga lampeggia tre volte, lentamente, in cima al pannello Log, che si aggiorna subito.

## 0.11.15 - 2026-10-25
- **Scheda Segnalazioni funzionante** (come JTDX): commento ADIF con rapporto dB e distanza, conversione RTTY, cancellazione dei dati dopo il log, server TCP per il record ADIF, spotting su PSK Reporter (**spento di base**: lo accendi tu dalla scheda; nessun invio verso internet parte da solo), invio a eQSL con la password protetta da Windows, ALL.TXT con e senza debug, stato dell'ultimo invio; scheda riordinata a riquadri.
- **Suoni per ogni funzione**: banco di 53 suoni sintetizzati (nessun file), menu «Suono» con ▶ in ogni riga della tabella dei colori nelle Notifiche e riquadro «Suoni» in fondo; senza suono assegnato non suona.
- **Livello Pwr**: memoria per banda spenta di fabbrica (come JTDX) e cursore sempre allineato al motore: corregge la potenza al minimo dopo un cambio di banda.
- **Messaggi a me**: se la stazione ha risposto alla tua chiamata compare la linguetta **verde** («ti ha risposto»); se ti chiama per prima resta quella rossa. **Gia' lavorati**: barrata tutta la riga.
- Barra in alto fissa in primo piano, guida visibile nelle impostazioni DXCC, caselle DXCC sempre con contorno.

## 0.11.14 - 2026-10-25
- **Bug del livello Pwr al cambio di banda corretto**: il cursore mostrava il massimo ma si trasmetteva al minimo, perche' la memoria del livello per banda ripristinava un livello vecchio senza che il cursore lo seguisse. Ora la memoria per banda e' spenta di fabbrica come in JTDX (un solo livello su tutte le bande; `AURORA_PWR_BAND_MEMORY=1` la accende) e il cursore segue sempre il valore del motore (ogni 2 secondi).
- Linea verticale che chiude la colonna paese e distanza presente anche nelle righe con l'etichetta colorata; frequenza Tx e Rx sulla riga del nominativo DX, a destra.

## 0.11.13 - 2026-10-25
- **Impostazioni riordinate**: pagine larghe a riquadri con cornice e celle a colonne, barra delle schede in due righe per tipo, scheda Notifiche come tabella vera con intestazioni, **schede Radio e Radio CAT unite**; anteprime dei colori con il nominativo dell'utente.
- **Scheda Audio funzionante**: ingresso e uscita a menu, canali, cambio a caldo con ripristino del dispositivo precedente se non si apre, salvataggio dei file audio nel formato di JTDX (Nessuno/Decodificati/Tutti).
- **Scheda DXCC**: stazione su una riga con bandiera e paese, campo di prova piccolo, numero dei QSO del log a destra del titolo, linee verticali piu' marcate nelle liste.

## 0.11.12 - 2026-10-25
- **Scheda Impostazioni «DXCC»**: scegli le bande e i modi da mostrare, i colori delle caselle per modo (lavorato/confermato, non confermato, mai lavorato) e dei sei NEW ONE/BAND/MODE e GRID, e le opzioni di aspetto; anteprima viva e ripristino dei colori di fabbrica.
- **Scheda DXCC sempre presente**, anche senza stazione (etichette e caselle grigie), senza spazio vuoto sotto.
- **Stazione DX** (etichetta gialla con nominativo, locatore, bandiera e paese) nel riquadro Trasmissione al posto del nominativo; titolo tolto e pastiglia tolta dalla barra.
- **Distanza a sinistra** nella colonna Attivita' di banda.
- **Esc piu' reattivo**: i comandi arrivati mentre si decodifica (STOP TX, Esc, Abilita Tx) valgono prima di decidere cosa trasmettere, e la pagina mostra subito la trasmissione ferma.

## 0.11.11 - 2026-10-25
- **Avviso di versione nuova** come piccola icona in testata, prima della lingua (un clic apre Installa ora, Note e download, Piu' tardi), al posto della barra larga.
- Base della scheda Audio come in JTDX (canali d'ingresso e d'uscita, cambio a caldo dell'uscita, salvataggio dei file audio nel formato di JTDX): pezzi del core pronti e provati, collegamento alla scheda nella versione successiva.
- **Importazione delle impostazioni da JTDX chiave per chiave**: le voci mancanti nel file di Aurora prendono il valore di `JTDX.ini` (altrimenti quello di fabbrica di JTDX); le scelte gia' salvate non si toccano. Corregge la chiamata fermata da «Ferma la Tx se il DX risponde a un altro», che Aurora aveva acceso mentre in JTDX era spento.
- **Schede Notifiche, Sequenza e Generali complete come in JTDX**: evidenziazioni «Nuovo» (zona CQ, zona ITU, paese, griglia, prefisso, nominativo, per banda e per modo), «gia' lavorato» (barrato, sottolineato, colorato o nascosto), avvisi e suoni per tipo (4 suoni, volume, prova, non suonare mentre trasmetti), scenari brevi con il numero di volte, priorita' ai CQ e alla distanza maggiore, interruttori uguali a quelli del pannello QSO.
- **Gia' collegati barrati**: nell'elenco dei messaggi (Attivita' di banda e CQ e novita') la stazione gia' nel log sulla stessa banda e nello stesso modo ha il messaggio barrato, come in JTDX; scheda Notifiche con colore, barra, sottolinea e «non mostrare». «Gia' lavorato» e' cio' che resta quando niente e' nuovo secondo le evidenziazioni accese (zona CQ, ITU, paese, griglia, prefisso, nominativo, «per banda» e «per modo»).
- **Schede Sequenza, Generali e Notifiche come in JTDX** con il motore proprio: contatori degli scenari brevi, ferma il Tx se il DX risponde a un altro, CQ rigorosa, priorita' ai CQ e alla distanza, interruttori del pannello QSO anche in Impostazioni (stesso stato); filtro del log, periodo di monitoraggio Tx, cambi di frequenza Tx durante la trasmissione, non monitorare all'avvio, riga vuota tra i periodi, azimut; evidenziazioni di «nuovo» a caldo, inverti colori, marcatori, sfondo ciano/giallo, avvisi sonori con suono a scelta, prova e silenzio mentre si trasmette. Voci non realizzabili spente con il motivo (`docs/impostazioni-motore-proprio.md`).
- Le etichette di novita' seguono l'ordine di JTDX (zona CQ prima del paese) e i valori di fabbrica di JTDX (paese e nominativo accesi, per banda e per modo).

## 0.11.10 - 2026-10-25
- **QSO gia' collegati barrati** (stessa banda e stesso modo, dal log interno, `wsjtx_log.adi` e Log4OM2) nelle liste Attivita' di banda e CQ e novita', con le scelte di JTDX: evidenzia, sottolinea o nascondi (Impostazioni -> Notifiche).
- **Schede Notifiche, Sequenza e Generali come in JTDX** (in corso di completamento: le voci non ancora disponibili sono elencate con il motivo).
- **Scheda DXCC compatta**: senza DIG, senza i numeri per banda e modo e senza i pulsanti Paese/Totali; si popola solo con un nominativo scelto e prende meno spazio, cosi' il log ne ha di piu'.

## 0.11.9 - 2026-10-25
- **Scheda DXCC sotto il log**: nello stesso pannello, il log di Log4OM2 in alto e la scheda DXCC sotto; il pannello del log e' piu' largo e la scheda si adatta (etichette e matrice in piccolo).
- **Logiche di QSO verificate nel programma di riferimento**: registrazione al primo 73/RR73, contatori, pausa per stazione, passaggio a Tx6/CQ, banda di guardia, watchdog, scelta di chi chiamare, avvio tardivo (finestra 13,64 s in FT8 e 6,04 s in FT4, si trasmette la coda) e ritrasmissione. Esc spegne solo Abilita Tx; «Invia» del testo libero non accende Abilita Tx; AutoSeq si spegne con un testo libero diverso da 73; `split` e' l'inverso di `pbTxLock`. Tx in zona libera (spenta di base: `AURORA_FREE_TX=1`).

## 0.11.8 - 2026-10-25
- **Scheda DXCC nella pagina Stazione**: pannello con le sei etichette (NEW ONE, NEW BAND, NEW MODE, NEW GRID, GRID BAND, GRID MODE) e la matrice dei paesi lavorati per banda (160...4 m e U) con righe FT8, FT4 e DIG; dati dal log interno, da `wsjtx_log.adi` e da Log4OM2. Logica verificata nel programma di riferimento (`docs/scheda-dxcc.md`). Esportazione e importazione ADIF dalla pagina Statistiche.
- **Tutto cio' che imposti resta impostato al riavvio**: interruttori (AutoSeq, 1 QSO, Risp B4, Bypassa, Salta Tx1, RRR, periodo Tx, AutoTX, Split), frequenze Tx e Rx, modo FT8/FT4, livelli Pwr per banda e **Abilita Tx** (scelta del proprietario) si salvano in `controls.json`. Monitora riparte sempre acceso.
- Logiche di banda satura e di QSO riverificate con il programma di riferimento (in corso).
- **Scheda DXCC per banda e modo**: nella pagina Statistiche (e in piccolo nel blocco Stazione DX) le sei etichette NEW ONE, NEW BAND, NEW MODE, NEW GRID, GRID BAND, GRID MODE per la stazione DX e la matrice dei paesi lavorati (righe FT8, FT4, DIG; colonne 160...4 m e U) con il totale, i colori verde/arancio/grigio, il tema chiaro e scuro e i suggerimenti in sei lingue. Dati dal log interno, dai file ADIF e da Log4OM2 (sola lettura), uniti senza doppioni; si aggiorna a ogni QSO. Logica in `docs/scheda-dxcc.md` (verificata nell'eseguibile di JTDX e in Decodium). Nuova rotta `GET /api/v1/dxcc-matrix`.
- **Log interno: esportazione e importazione ADIF**: `GET /api/v1/log/export.adi` (formato di JTDX, intervallo di date) e `POST /api/v1/log/import` (senza doppioni, per ripartire dal proprio storico, per esempio `wsjtx_log.adi`), con i pulsanti nella pagina Statistiche. Il log interno (`logbook.db`) passa alla versione 2: ora di inizio e di fine e stato delle conferme.

## 0.11.7 - 2026-10-25
- **Cursore Pwr come in JTDX**: potenza massima in alto (0 dB), minima in basso; verificato nel programma e nel sorgente (`attenuazione = (450 - valore) / 10`). Prima era invertito.
- **Il livello Pwr agisce anche durante la trasmissione**: il guadagno lo applica il dispositivo audio mentre suona, con una rampa senza click, e il cursore lo aggiorna subito (anche al cambio banda con la memoria per banda).
- **Tx/Rx Split acceso si vede acceso** nel pannello Comandi (prima restava senza evidenza). Con Split acceso le barre Tx e Rx della cascata sono indipendenti; spento, Tx segue Rx.

## 0.11.6 - 2026-10-25
- **Flusso WSJT-X verso GridTracker e Log4OM2 con il motore proprio**: Aurora manda gli stessi messaggi UDP di JTDX (Heartbeat, Stato con il nominativo in chiamata, Decodifiche, Clear, QSO registrato, ADIF, Close), copiati dal programma con il reverse; GridTracker li gira a Log4OM2. I comandi di ritorno (Reply, Halt, testo libero, frequenza) si accettano solo se acceso `AURORA_UDP_ACCEPT=1`.
- **Impostazioni di Aurora** (scheda Segnalazioni come in JTDX, salvate in `settings-motore.json`): server UDP primario e secondario, invio ADIF, richieste UDP; le voci non ancora disponibili sono visibili e spente, con il motivo.
- **ALL.TXT** scritto dal motore proprio nel formato di JTDX (mensile, decodifiche, righe `Transmitting`, `QSO logged`); `AURORA_ALL_TXT=0` lo spegne. Studio con REA di JTDX e Decodium in `docs/analisi-all-txt-e-aggiornamenti.md`.
- **Hamlib incluso nell'installatore** (`rigctld` e DLL nella cartella `hamlib`), condivisione della radio con altri programmi (porta 4532), porte virtuali VSPE riconosciute e guida passo per passo sulle porte COM nella Guida in sei lingue.
- **STOP TX e tasto Esc immediati**: l'arresto di audio e PTT non aspetta piu' il ciclo del motore, che puo' essere occupato a decodificare.
- **Mappa**: i pulsanti +, - e casa funzionano (zoom senza animazione).
- **S-meter stimato dall'audio** per le radio senza misuratori (per esempio con OmniRig).
- **S-meter stimato dall'audio** (radio senza misuratori, per esempio con OmniRig): il motore proprio misura il livello RMS dell'audio a 12 kHz a finestre di 150 ms e lo converte in punti S (6 dB per punto, oltre S9 si contano i dB). Il riferimento e' relativo: il pavimento di rumore e' il 10° percentile degli ultimi 30 s (inseguito lentamente), S9 sta a 40 dB sopra (il rumore cade a circa S2); attacco rapido e rilascio di circa 400 ms. Si ferma in trasmissione e con Monitora spento. Taratura: `AURORA_SMETER_S9_DB` (dB tra pavimento e S9, da 20 a 70, di base 40). Nello stato la stima esce in `meters` con `estimated: true` e solo `s_points`/`s_over_db`; con i misuratori veri della radio si usano quelli. Il display mostra `~S6` e il testo alternativo dice «S-meter stimato dall'audio» (6 lingue).

## 0.11.5 - 2026-10-25
- **QSO verso Log4OM2 con il motore proprio**: Aurora manda il record ADIF di ogni QSO registrato all'indirizzo del secondo server UDP di JTDX (`UDP2Server`, `UDP2ServerPort`, letto da `JTDX.ini`); prima, senza JTDX, non arrivava piu' niente.
- **FT4 nel motore proprio**: il pulsante FT4 porta davvero il motore in FT4 (periodi da 7,5 s, decodifica e trasmissione).
- **Salta Tx1 e periodo di risposta**: la risposta va nel periodo opposto a quello del DX e Salta Tx1 agisce subito; il pulsante del periodo Tx vale.
- **Comandi della pagina**: Gen.Msgs, Split, copie di frequenza Rx/Tx, Prepara e Invia del messaggio libero (13 caratteri come JTDX).
- **Cambio di banda come JTDX** (verificato con il programma): ferma la trasmissione, azzera la Stazione DX e svuota Attivita' di banda e CQ e novita'; vale anche quando la banda la cambia la radio.
- **Misuratori della radio** letti da Hamlib (S-meter, potenza, ROS, ALC) e passati al display.
- **Tabella dell'attivita' di banda** compatta e tema chiaro leggibile sulle righe che mi chiamano.

## 0.11.4 - 2026-10-25
- **Nuovo logo**: la cascata con le tracce dei segnali FT8, in tutte le icone di Windows, nella favicon e nell'app per telefono.
- **Logo animato in alto a destra**: la cascata scorre (si ferma con il movimento ridotto del sistema).
- **Schermata di avvio**: logo grande, nome, motto nelle sei lingue e versione, con un breve saluto a otto toni (se il sistema permette l'audio); si chiude da sola o con un clic.

## 0.11.3 - 2026-10-25
- **Trasmissione del motore proprio**: doppio clic su un messaggio, CQ, messaggio libero, frequenza Tx e STOP TX arrivano al motore di Aurora (sequenza dei sei messaggi con AutoSeq, audio in uscita, PTT sulla linea RTS o DTR di una porta COM, via OmniRig oppure VOX; uscita audio e PTT si leggono da `JTDX.ini` se c'e'). Il livello segue il cursore Pwr. Il QSO a fine sequenza finisce nel log.
- **Trasmissione sempre abilitata, nessuna opzione**: tolto `AURORA_ALLOW_TX` e il messaggio «Trasmissione chiusa». Restano STOP TX, i tetti e le automazioni spente di base.
- **Decodifica piu' sensibile**: sottrazione dei segnali decodificati, filtri e aiuto a priori (AP); sensibilita' sintetica dall'83% al 93%.
- **CAT per tutte le radio**: scheda Impostazioni -> Radio CAT con Hamlib (`rigctld`), elenco dei modelli, rilevamento della radio, profili con nome, riconnessione automatica e PTT che si spegne alla chiusura (`docs/cat-radio.md`).
- **Display della radio**: cinque stili (VFD, strumento analogico, TFT, LCD ambra, LED) a scelta nelle Impostazioni, piccolo in testata, alimentati dal CAT; STOP TX e gli altri controlli spostati accanto.
- **Lingua con le bandiere** e **tabella dell'attivita' di banda** con bandiere piu' grandi, distanza stretta a sinistra e etichette piu' larghe.
- **Niente vassoio di sistema**: la X chiude tutto come una normale applicazione.
- **Il cambio modo porta la radio sulla frequenza di quel modo** nella banda in uso, come nelle Impostazioni -> Frequenze.
- Analisi con REA di JTDX e Decodium in `docs/analisi-*.md`.

## 0.11.2 - 2026-10-25
- **Pulsanti del motore proprio**: con Aurora da sola, Monitora (parte **sempre acceso** all'avvio), Ferma, Hound, Modo SWL, Sinc, AGCc, Filtro e gli altri non cercano piu' JTDX: lo stato sta in Aurora e Monitora agisce sul decoder (spento = non si decodifica). La frequenza e il cambio banda passano dalla radio (OmniRig). Abilita Tx, AutoTX e FT4 restano chiusi finche' non sono collegati.

## 0.11.1 - 2026-10-25
- **Aurora funziona da sola, senza JTDX**: nel programma Windows il motore e' quello proprio (`AURORA_ENGINE=native`): ascolta l'ingresso audio (lo stesso della cascata), decodifica FT8 e pubblica messaggi, paese e novita' e lo stato della stazione (frequenza letta da OmniRig). Per ora **solo ricezione**: la trasmissione del motore proprio non c'e' ancora e i comandi di trasmissione restano chiusi. `AURORA_ENGINE=jtdx` rimette JTDX.
- **FT4 nel motore proprio** (crate `ft4`: modulazione, sincronismo, decoder con sottrazione; non ancora collegato all'ingresso audio).
- **Registratore dei periodi**: il motore proprio salva gli ultimi 400 periodi (circa 144 MB) in WAV a 12 kHz in `recordings` nella cartella dei dati, per misurarlo sulle stesse registrazioni (`AURORA_NATIVE_RECORD=0` lo spegne).
- **CAT con Hamlib per tutte le radio (fondamenta)**: modulo `rig-control::hamlib` che lancia `rigctld` come processo nascosto e ci parla via TCP (frequenza, modo, PTT, split), con elenco dei modelli (`rigctl -l`, FT-2000 compresa); provato con il modello dummy. Manca ancora la schermata Impostazioni → Radio e il collegamento alla scelta del backend.
- **Confronto dei modi con Decodium**: `docs/confronto-modi-decodium.md` (FT4, JT65, JT9, JT4, FST4, Q65, MSK144, WSPR, CW, RTTY, SSB, SSTV) con l'ordine di integrazione nel motore proprio.

## 0.11.0 - 2026-10-25
- **Automazioni in banda affollata**: pausa per stazione che scade (i tentativi falliti si dimenticano dopo 15 minuti, regolabile), priorita' a punteggio (novita' e segnale insieme) e rispetto dei CQ direzionali («CQ NA» solo dal Nord America, «CQ DX» solo da fuori dal proprio continente, dal nominativo letto da JTDX). Dalle analisi di Decodium (`docs/analisi-decodium-banda-satura.md`, `docs/analisi-decodium-decoder.md`).
- **Cascata: nero, guadagno, contrasto e velocita'**: quattro regolazioni sul bordo alto della cascata (si vedono passando il mouse, sempre sul telefono) come in Decodium; agiscono sul disegno e quindi su tutta la storia, e restano salvate.
- **Cascata piu' reattiva**: niente piu' media a 4 righe (mostrava 3,8 righe al secondo); ora scorre a 15 righe al secondo come Decodium, con il doppio di storia. La media si puo' rimettere con la chiave `aurora-wf-rows` (1-4).
- **Motore proprio, ricezione FT8 (in ombra)**: crate `ft8` (messaggi a 77 bit, CRC, LDPC con BP e OSD, sincronismo, decoder del periodo con sottrazione, modulazione GFSK) e crate `engine-native` (audio a 12 kHz, periodi UTC di 15 s, decodifica, confronto con JTDX). Decodifica in ombra accanto a JTDX, scrive `native-decodes.log` e `native-parity.log` nella cartella dei dati e racconta il confronto in `GET /api/v1/engine/native`. Acceso nel programma Windows (`AURORA_NATIVE_DECODE=0` lo spegne). Algoritmi di JTDX 2.2.159 e WSJT-X (GPL 3).
- **Analisi di Decodium** (sorgente pubblico e REA): CAT per tutte le radio (`docs/analisi-decodium-cat.md`), cascata (`docs/analisi-decodium-cascata.md`), banda satura (`docs/analisi-decodium-banda-satura.md`).

## 0.10.6 - 2026-10-24
- **Niente finestra di PowerShell**: cambiando banda (e nelle altre letture della radio) si apriva per un attimo una finestra nera di PowerShell; ora parte nascosta, come gia' faceva la sessione fissa. Vale anche per l'avvio dell'installatore dell'aggiornamento e per la correzione dell'ora.

## 0.10.5 - 2026-10-24
- **Aggiornamento automatico riparato**: l'installatore partiva e si chiudeva subito perche' la riga che chiude Aurora chiudeva anche i suoi figli, installatore compreso. Ora chiude solo il programma e Aurora lancia l'installatore staccato da se' (`cmd /C start`). Dalla 0.10.5 in poi l'aggiornamento da Aurora funziona; chi ha la 0.10.4 installa la 0.10.5 a mano una volta.
- **Licenza GPL-3.0 (solo)**: Aurora passa da «3 o successiva» a «3», perche' il motore FT8/FT4 proprio porta in Rust algoritmi di JTDX e WSJT-X (GPL 3). Manifest, README, installatore e script delle licenze allineati.

## 0.10.4 - 2026-10-24
- **Trasmissione aperta nel programma Windows**: `AURORA_ALLOW_TX=1` e' il predefinito (scelta del proprietario); `AURORA_ALLOW_TX=0` in `aurora.env` la chiude. STOP, tetti e automazioni spente di default restano.
- **Monitora acceso all'avvio**: appena il motore risponde (anche se parte dopo Aurora, fino a dieci minuti) l'ascolto si accende; `AURORA_MONITOR_ON_START=0` lo lascia com'e'.
- **Aurora riparte da dove l'hai lasciata**: ultima pagina aperta, ultima scheda delle impostazioni e dimensione/posizione della finestra (con controllo che non finisca fuori da un monitor staccato).
- **Barra degli aggiornamenti**: «Installa ora» compare anche quando la versione nuova e' arrivata a pagina gia' aperta; «Note e download» apre il browser di Windows invece di non fare nulla.

## 0.10.3 - 2026-10-24
- **Installazione forzata sopra una versione aperta**: l'installatore (e il disinstallatore) chiude Aurora da solo, anche se e' nascosta nel vassoio, e prosegue senza fermarsi con «Aurora e' in esecuzione!». Il core riparte al prossimo avvio. Vale dalla 0.10.3: chi ha una versione piu' vecchia deve chiudere Aurora a mano una volta (vassoio, Esci).

## 0.10.2 - 2026-10-24
- **Programma Windows senza associazione**: la finestra di Aurora sul PC entra da sola, senza «Associa questo dispositivo». Vale solo per chi arriva da questo stesso PC (mai da un proxy o da un tunnel); i telefoni e gli altri PC chiedono sempre il codice. Si spegne con `AURORA_TRUST_LOCAL=0` in `aurora.env`.

## 0.10.1 - 2026-10-24
- **Licenze**: `THIRD-PARTY-NOTICES.md` (avvisi di terze parti) e `docs/licenze-terze-parti.md` (tutte le dipendenze con la licenza, generato da `scripts/licenze-terze-parti.py`, controllo che siano compatibili con la GPL-3.0-or-later). Autore con nominativo (IU3WJQ) in README, pacchetti, installatore e piede dell'interfaccia.
- **Programma Windows con installatore** (`desktop/`, Tauri 2): Aurora si installa con un installatore personalizzato (logo, autore, licenza GPL, barra laterale e intestazione con il marchio, italiano e inglese, senza permessi di amministratore). Il core gira dentro il programma e la finestra mostra la sua pagina; chiudendola Aurora resta nel **vassoio** (apri, installa aggiornamento, cerca aggiornamenti, avvia con Windows, cartella dei dati, esci), parte con Windows e una seconda copia mostra la prima. Trova da sola JTDX, il suo log, `cty.dat`, Log4OM2 e l'ingresso audio; le impostazioni si danno in `%APPDATA%\Aurora\aurora.env`. Trasmissione sempre chiusa finche' non la si apre.
- **Aggiornamento automatico completo**: notifica di Windows quando esce una versione nuova, voce «Installa Aurora X» nel vassoio e «Installa ora» nella pagina; scarica il pacchetto e la firma, **installa solo con firma minisign valida** (chiave pubblica incorporata, privata fuori dal repository), mai in trasmissione; l'installatore riapre Aurora. `scripts/rilascio-windows.ps1` prepara installatore, firma e somme di controllo; guida in `docs/installer-windows.md`.
- **Mappa come GridTracker2**: rifatta con Leaflet. Terreno e confini veri (tessere Esri National Geographic), zona di notte calcolata dal Sole e aggiornata ogni minuto, equatore, tropici e circoli polari con il nome, quadrati lavorati in giallo, stazioni ricevute, linea gialla fino alla stazione scelta, stella sulla propria stazione e, passando il cursore, coordinate, distanza, direzione e locatore. «Sfondo reale» e «Giorno e notte» si accendono e spengono (e si ricordano); senza lo sfondo resta la mappa disegnata dal programma, che funziona anche senza internet. Le tessere vengono da internet: il sito vede quali zone guardi, non il tuo nominativo.
- **Pagina Propagazione da cruscotto**: tre quadranti luminosi (flusso solare, indice A, indice K) con il giudizio a colori, i dati del Sole in tessere, la matrice delle bande per giorno e notte con il giorno o la notte reali sul tuo QTH e la banda in uso evidenziati, e per chi ti ha ricevuto: statistiche, mappa con una linea sul percorso reale colorata per banda, barre delle stazioni per banda e tabella.
- **Comandi a JTDX molto piu' rapidi**: Abilita Tx, la scelta del messaggio Tx, il cambio modo, la frequenza Rx e il livello Pwr passano da una sessione PowerShell sempre aperta che ricorda per dieci minuti i controlli della finestra di JTDX. Misurato dal vivo: un comando scende da circa 1 secondo a circa 60 ms, la lettura periodica da circa 1 secondo a circa 460 ms. Due sessioni (comandi e letture) cosi' una lettura lenta non fa aspettare mai un comando; si riaprono da sole se si bloccano; si riscaldano all'avvio e ogni cinque minuti.
- **Priorita' tra piu' CQ nello stesso ciclo**: i messaggi di un ciclo si raccolgono per 350 ms e l'automazione risponde a **uno solo**, il migliore. Regola «Con piu' CQ nello stesso ciclo rispondi a»: la novita' piu' rara (prima la lista dei desiderati, poi paese nuovo, nuovo su banda, zona, griglia; a parita' il segnale piu' forte) oppure il segnale piu' forte. Il registro dice quale e' stato scelto e quali sono stati lasciati. Tetti e salvaguardie valgono per la risposta scelta.
- **Cambio banda: il modo della radio si rimette**: se la radio, cambiando banda, richiama il modo memorizzato per quella banda (per esempio USB al posto di USB dati), Aurora riscrive il modo di prima, solo se e' cambiato e se OmniRig lo permette per quella radio. Da provare con la radio.

## 0.10.0 - 2026-10-24
- **Telefono** (schermi fino a 640 px): la pagina Stazione diventa a schede (Attivita' di banda, CQ, Trasmissione, Comandi, Cascata, DX Cluster, Log), una alla volta a tutta larghezza e con la scelta ricordata; menu e testata compatti con scorrimento di lato; modo, banda, comandi e interruttori del QSO in griglie a colonne uguali con bersagli da 44 px; campi a 16 px (niente zoom); messaggi su due righe con il testo leggibile; STOP TX sopra la riga in fondo. Corretti anche i pannelli con elenco che si schiacciavano a zero su schermi stretti. Sopra i 640 px non cambia nulla.
- **Aggiornamento automatico, base**: il core scarica il pacchetto di installazione dalla release (anche da un repository privato col token), ne verifica la firma minisign e lo installa solo se valida; `POST /api/v1/update/install` (solo dal PC, mai in trasmissione) e pulsante «Installa ora» nella barra degli aggiornamenti, visibile solo quando il programma sa installare (`can_install`). Il guscio Windows che lo usa non c'e' ancora.
- **Automazione, filtro dei falsi decode**: prima di rispondere a un CQ si scartano i messaggi segnati «?» dal motore, i nominativi senza la forma di un nominativo e i segnali sotto -23 dB di stazioni mai sentite in sessione; il motivo compare nel registro delle decisioni. Non cambia l'elenco dei messaggi.
- **Automazione, risposta ai desiderati**: nuova regola «Rispondi anche ai CQ della lista dei desiderati» (spenta di default) che usa la stessa lista degli avvisi, con filtro di banda sulla frequenza della radio e tutte le salvaguardie (segnale minimo, tentativi, tetti, modo reale solo dal PC, trasmissione chiusa di default).
- **Servizi online a richiesta** (scheda Impostazioni > Servizi online, **spenti di default**): *PSK Reporter* (chi ha ricevuto il tuo nominativo nelle ultime 3 ore, con distanza dal tuo locatore e il piu' lontano) e *propagazione* da hamqsl.com (flusso solare, indici A e K, condizioni per gruppo di bande di giorno e di notte, con la banda in uso evidenziata). Nuova pagina Propagazione. Sono richieste di sola lettura e rare; ogni servizio dice cosa vede il sito; non si invia mai nulla di cio' che si riceve o trasmette.
- **Diagnosi automatica** nella pagina Stazione: avvisa quando l'orologio e' fuori oltre il 4 % del periodo (8 % = problema), l'ingresso audio e' saturo, muto o debole, manca il nominativo nel motore o non si decodifica nulla da 3 minuti; ognuno con il modo di sistemarlo. Sparisce quando e' tutto a posto.
- **Spot del cluster sulla cascata**: gli spot della banda in uso che cadono dentro la cascata (frequenza dello spot meno quella della radio) compaiono in basso con tacca e nominativo, su piu' righe se vicini, per dieci minuti; un clic porta la frequenza di ricezione (Rx) su quella dello spot. Solo ricezione, non trasmette.
- **Storico dei messaggi**: ogni messaggio ricevuto si ricorda (`data/history.sqlite`, 30 giorni, `AURORA_HISTORY_DAYS`) e si cerca nella nuova pagina Storico per nominativo o testo, banda, modo e periodo, con pagine da 100 e svuotamento su conferma (`GET/DELETE /api/v1/history`, `GET /api/v1/history/stats`). Non e' il log dei QSO e non vi finisce nulla.
- **Filtro «Nascondi i CQ di stazioni gia' collegate su questa banda»** nella scheda Filtri: gli altri messaggi di quelle stazioni restano visibili.
- **Livello RX**: indicatore del livello dell'audio in ingresso accanto al cursore Pwr (valore medio, picco, stato Muto/Basso/Giusto/Alto/Saturo) con avviso di saturazione dopo 3 secondi e di silenzio dopo 8; evento `audio_level` sul flusso. Idea dal confronto con Decodium, scritta da zero.
- **Volume di registrazione di Windows**: cursore e pulsante AUTO accanto all'indicatore Rx (`GET/PUT /api/v1/input-level`), sul dispositivo da cui viene la cascata, lo stesso di JTDX. AUTO scende subito se il segnale satura, sale piano se resta debole, non agisce in trasmissione e si spegne se muovi il cursore; la scelta si ricorda in `data/input-level.json`.
- **Licenza**: Aurora e' rilasciata con la GNU GPL versione 3 o successiva (`LICENSE`, `license` nei manifest, badge del README).
- Studio di Decodium 4.0 (GPL-3.0) e confronto delle funzioni che Aurora non ha: `docs/confronto-decodium.md`.
- **Aggiornamenti** (Impostazioni → Aggiornamenti): Aurora controlla ogni qualche ora l'ultima release sul repository GitHub (nuovo crate `updater`; repository e intervallo a scelta, anche le versioni di prova, token di sola lettura per un repository privato che non esce mai dal programma) e, se e' piu' nuova di quella in uso, mostra una barra in alto con note e link, la manda con un evento a tutte le pagine aperte e, con l'indirizzo ntfy, anche sul telefono; avvisa una volta sola per versione, anche dopo un riavvio. Rotte `GET/PUT /update` e `POST /update/check`. Non scarica ne' installa nulla: l'installazione automatica spetta al programma Windows (da fare).
- **Lista dei desiderati** (Impostazioni → Desiderati): nominativi, prefissi, paesi e griglie da collegare, con filtro di banda e attesa tra due avvisi. Il core guarda ogni messaggio decodificato e ogni spot del cluster (anche a pagina chiusa); alla prima apparizione una barra gialla in alto (con suono se gli avvisi sonori sono accesi, e notifica del browser se consentita), la riga evidenziata negli elenchi e, con un indirizzo **ntfy**, la notifica sul telefono. Rotte `GET/PUT /wishlist` e `POST /wishlist/test`; nuovo crate `wishlist`.
- **Mappa** (`#/mappa`): planisfero con i quadrati locatore gia' lavorati nel log di Log4OM2 (piu' QSO, piu' colore; filtro per banda), le stazioni che si ricevono ora dal loro locatore (CQ e risposte, colori delle etichette del motore) e la tua posizione. Rotella o + e − per ingrandire, si trascina. Nuova rotta `GET /map/worked` (aggregata nel database: 17.000 QSO diventano 1.500 righe). Il flusso dei dati ora sta nell'applicazione e non nella pagina della stazione: cambiando pagina i messaggi continuano ad arrivare.
- Interruttori del QSO allineati alla finestra di JTDX: pulsante AutoSeq con il livello scritto dal motore («AutoSeq 3») e casella RRR (senza spunta il Tx4 e' RR73, con la spunta RRR).
- Impostazioni → Generali: casella «Cambiando banda o modo svuota l'attivita' di banda» (accesa di base). Vale per i cambi fatti da Aurora, subito, e per quelli fatti nel motore; spenta l'elenco resta, e «Cancella» lo svuota a mano.
- Riavvio di Aurora: i dati arrivano subito. Prima lo stato di JTDX (frequenza, modo, DX) compariva solo a fine periodo, fino a 13-15 secondi dopo, e nel frattempo anche STOP e i comandi non partivano. Ora Aurora legge lo stato dalla finestra di JTDX in meno di un secondo e ricorda su disco indirizzo e identificativo di JTDX (`data/jtdx-peer.txt`), cosi' i comandi, compreso STOP, raggiungono JTDX subito; la pagina si riconnette in 2 secondi al massimo (prima 8). I messaggi decodificati restano quelli del periodo in corso: nessuna vecchia stazione ricompare.
- Le letture da JTDX con l'accessibilita' di Windows escono ora in UTF-8 (prima la console li rovinava: lo spazio non divisibile della frequenza diventava un carattere illeggibile).
- Barre Rx (verde) e Tx (rossa) sulla cascata larghe quanto il segnale del modo, dalla frequenza verso destra: FT8 50 Hz (piu' stretta), FT4 83 Hz; per gli altri modi resta la barra sottile.
- Messaggi Tx1-Tx6 come nel motore: Aurora legge dalla sua finestra i testi veri (rapporto e CQ come li ha scritti) e il pallino selezionato, cioe' da dove trasmette; con «Salta Tx1» si parte da Tx2 e la prima riga si vede barrata. I messaggi si scelgono a mano con un clic (`POST /commands/tx-message`): il motore trasmette da quello e poi prosegue da solo. La riga e' accesa forte mentre si trasmette e col solo bordo mentre aspetta il turno.
- Orologio UTC (HH:MM:SS) accanto alla barra del periodo, con la stessa grafica e la stessa misura della barra.
- Cambio banda piu' veloce: da circa 2,7 a circa 0,9 secondi (attese a scatti brevi, split toccato solo se serve). Il pulsante di banda o di modo scelto si accende subito e resta cosi' finche' il motore non conferma, senza tornare indietro e poi riavanzare; se il comando fallisce torna com'era. Vale anche per il doppio clic sul cluster.
- Tasto del periodo di trasmissione come nel motore: «Tx 00/30» o «Tx 15/45» (FT4: «Tx 00/15» o «Tx 7,5/22,5»), di due colori, un clic passa dall'uno all'altro.
- Cascata: una riga per pixel con scorrimento continuo verso il basso, righe mediate (circa 4 al secondo) e filtro orizzontale: niente piu' effetto serpente.
- Attivita' di banda: l'etichetta colorata resta dentro la sua colonna (testo lungo con i puntini); Log: carattere piu' grande.
- Stazione DX: la riga Tx in corso si riconosce dal tipo di messaggio (locatore, rapporto, R+rapporto, RR73, 73, CQ) anche se il testo non coincide col modello, e mostra il testo davvero trasmesso.
- Attivita' di banda: la tacca rossa delle chiamate verso di te non compare piu' sui messaggi di chiusura (RR73 e 73), a QSO concluso.
- Menu in alto e schede delle Impostazioni: la voce in cui ci si trova e' piena e in grassetto (anche `aria-current`).
- Tema scuro: pannelli con fondo pieno, senza vetro sfocato dietro al testo, e tabelle del cluster e del log a corpo intero: i nominativi non risultano piu' sfuocati.

## 0.9.0 - 2026-10-24
- **DX Cluster** (crate `dx-cluster`): client telnet verso server pubblici (catalogo verificato) o propri, con accesso col nominativo, riconnessione, paese dal `cty.dat`, filtri della vista e comandi solo di consultazione (`sh/`, `set/`...): mai spot o messaggi pubblici. Finestra a sinistra di Comandi (DE, Freq, DX, bandiera, Paese, Modo, Commenti, UTC), doppio clic = la radio va sulla frequenza esatta dello spot (`POST /commands/frequency`, solo dentro le bande dei radioamatori, mai in trasmissione). Scheda DX Cluster nelle impostazioni con LED di raggiungibilita' dei server (`POST /dx-cluster/test`), salvataggio automatico e spento di default.
- **Client NTP** (crate `clock-sync`): scarto dell'orologio dai server NTP, controllo periodico, correzione dell'ora di Windows (amministratore, solo rete di casa), indicatore «Orologio» e DT mediano (il «Med» di JTDX) nella barra di stato, scheda Orologio.
- **Impostazioni di JTDX** lette dal suo `JTDX.ini` (`GET /engine-config`, `AURORA_JTDX_INI`, senza password): UDP, radio, audio, sequenza, avvisi, avanzate. Si modificano dall'interfaccia (`POST /engine-config`: chiude JTDX, scrive il file con copia di sicurezza, lo riavvia; mai in trasmissione, solo rete di casa) con una barra «Applica e riavvia» / «Annulla» e le voci cambiate evidenziate.
- **Log di Log4OM2** in sola lettura (`GET /log4om`, `AURORA_LOG4OM_DB`): finestra Log accanto all'attivita' di banda, numero di QSO scelto in Impostazioni.
- Preferenze dell'interfaccia salvate sul server (`data/ui-settings.json`, separate per PC e telefono). Le schede Cluster e Orologio si salvano da sole.
- **Radio**: cambiando banda lo split della FT-2000 si spegne (OmniRig `SetSimplexMode` lo lasciava acceso); il cursore Pwr si regola anche a trasmissione chiusa, in basso la potenza massima come in JTDX; modo JT accanto a FT8 e FT4; comandi di ricezione di JTDX (Hound, Modo SWL, Monitora, Sinc, AGCc, Filtro, Ferma, Decodifica, Cancella) e barra del periodo.
- Doppio clic: la stazione scelta compare subito e resta finche' JTDX non la conferma; avviso se JTDX accetta i Reply solo per CQ e 73. Doppio Esc: libera la stazione da chiamare (Canc DX). Aprendo Aurora non si rivedono piu' le stazioni di prima (`AURORA_REPLAY_ON_CONNECT` ora spento).
- Interfaccia: Attivita' di banda a colonne con griglia su un rigo solo, barra di stato essenziale, modi e bande sulla prima riga, contrasti dei temi chiaro e scuro, frequenze scritte `21.074,0`, piede di pagina sottile.
- L'interfaccia non nomina piu' JTDX: nei testi (sei lingue) e nel codice dell'app si parla di Aurora e di «motore»; la rotta delle impostazioni del motore e' ora `/engine-config` (era `/jtdx-config`).
- DX Cluster: i filtri Banda e Modo sono a scelta multipla (menu a caselle leggibile in entrambi i temi, anche «La mia banda»); le scelte si ricordano.
- Tema scuro, Stazione DX: righe Tx1-Tx6 neutre con una sola tinta per la riga in corso, testo piu' nitido.
- Cambio banda: OmniRig non rende scrivibile `Freq` sulla FT-2000 (il comando pareva riuscito ma la radio restava ferma): ora si scrive `FreqA` e si attende la frequenza nuova.
- Lo script `avvia-sviluppo.ps1` apre la trasmissione (con `-Chiusa` resta chiusa) e collega JTDX.ini, il log di Log4OM2 e OmniRig. Avvio pulito: chiude le copie dell'avvio precedente, apre una sola finestra di Windows Terminal e tiene una sola copia di JTDX; il server di sviluppo (5173) parte solo con `-Sviluppo`.
- Cambio banda: aspetta fino a circa 3 secondi che OmniRig sia in linea e ritenta una volta. Cluster: frequenza senza decimale. Attivita' di banda: distanza senza parentesi quadre. Valori di `AcceptUDPReplyMessages` corretti (1 = solo CQ, 2 = CQ e 73, 3 = qualsiasi). L'avviso «buffer audio perso» compare una volta a ogni 10, 100, 1000 occorrenze.

## 0.8.1 - 2026-10-24
- Tasto Esc: ferma la trasmissione e spegne AutoTX e Abilita Tx, in tutte le pagine; si spegne in Impostazioni → Generali.
- Il doppio clic su un messaggio accende anche Abilita Tx (con la trasmissione aperta): con «1 QSO» JTDX lo spegne a ogni QSO finito e non richiamava piu' la stazione scelta.
- Blocco DX della scheda Trasmissione piu' stretto.
- Cursore Pwr verticale reso uguale in ogni browser (un cursore orizzontale ruotato): su alcuni browser il verso era invertito e portava il livello al minimo invece che al massimo. In alto e' sempre il 100%.

## 0.8.0 - 2026-10-24
- Pannello Comandi come JTDX: AutoSeq, 1 QSO, Risp B4, Bypassa, Salta Tx1, Periodo Tx, AutoTX e Abilita Tx; frequenze Tx/Rx con le frecce di copia e Tx/Rx Split; Canc DX e Gen.Msgs; CQ e messaggio libero. Nuove rotte `GET /controls` e `POST /commands/control` (elenco chiuso: niente accordo ne' log; Abilita Tx e AutoTX si accendono solo con la trasmissione aperta, spegnerli e' sempre permesso).
- Scheda Trasmissione in due blocchi (stazione DX con Tx1-Tx6, e interruttori del QSO) con il livello Pwr verticale a destra.
- Doppio clic su un messaggio: la stazione compare subito nel blocco DX e JTDX la chiama al momento giusto; l'opzione si spegne in Impostazioni → Generali.
- Corretto il cambio modo FT8/FT4: prima accendeva solo la casella senza far cambiare modo a JTDX; ora preme il pulsante e resta nella banda di prima, sulla frequenza che la tabella indica per il nuovo modo.
- Cambio banda e modo si vedono subito nella pagina, senza aspettare il prossimo stato di JTDX.
- STOP TX piu' piccolo e discreto a riposo, pieno in trasmissione; l'esito dei comandi e' una nota che sparisce da sola e non occupa spazio.
- Pulsanti di modo e di banda a misura fissa; FT8 viola e FT4 ambra, anche da spenti.

## 0.7.0 - 2026-10-24
- Guida in-app (`#/guida`): 11 argomenti brevi nelle sei lingue, raggiungibile dalla testata e dalla scheda Avanzate.
- Pagina Statistiche (`#/statistiche`): premi DXCC, zone CQ e ITU, quadranti, prefissi, QSO per banda e paesi mancanti, dal log ADIF.
- Elenco messaggi: i propri messaggi trasmessi compaiono come righe `Tx` (una per trasmissione), in ordine d'orario, senza risposta al doppio clic.

## 0.6.0 - 2026-10-24
- Sei lingue (italiano, inglese, tedesco, francese, spagnolo, portoghese) con selettore nella testata e un tooltip su ogni controllo; i testi stanno in tabelle per area (`app/src/i18n/strings`) e i test impediscono chiavi mancanti o segnaposto diversi.
- Impostazioni a 13 schede come JTDX: generali, radio, audio, sequenza, macro TX, segnalazioni, frequenze, notifiche, filtri, programmazione, avanzate, accesso, finestre, bande.
- Filtri dei messaggi (continenti, paesi, nominativi, solo CQ/RRR/RR73/73, non standard, proprio continente), preferenze di visualizzazione (miglia, paese, bandiera, distanza, DT), flag evidenzia/suono per ogni tipo di messaggio, macro TX (@ DX, & io, # rapporto).
- Frequenze di lavoro per banda e modo (FT8/FT4) modificabili e salvate; il cambio banda le usa. Programmazione delle bande per orario UTC (fino a 5 righe).
- Accesso: durata del codice di associazione decisa dall'operatore (1-60 minuti, predefinita 10, solo dal PC), accesso senza codice per le prove (solo rete di casa, mai da proxy, mai al riavvio, `AURORA_OPEN_ACCESS`), elenco e revoca dei dispositivi, codice con QR dalle impostazioni.
- Stazione: bandiere dei paesi, colonne a larghezza fissa che si adattano al pannello, etichette corte con il nome intero nel tooltip, stazione chiamata in evidenza, chiamate verso di te in rilievo con tacca rossa e avviso sonoro dedicato, doppio clic per rispondere (un clic seleziona soltanto), fase del QSO nel pannello Tx, DX e messaggio in trasmissione.
- Cascata ridimensionabile a mano anche da telefono; il trascinamento dei pannelli non li fa piu' sparire.
- Livello audio di uscita (cursore Pwr di JTDX) con il suggerimento sull'ALC: `GET/PUT /api/v1/output-level`, la modifica richiede la trasmissione aperta.
- Continente in ogni messaggio e nello stato; il simulatore e i test non contengono nominativi reali.
- Corretto: con l'accesso senza codice il flusso `/stream` veniva chiuso ogni secondo (il dispositivo virtuale non e' nell'archivio), cosi' sul telefono comparivano "Scollegato", lampeggio e nessun dato. Ora il flusso resta aperto finche' l'accesso senza codice e' acceso.

## 0.5.0 - 2026-10-24

## 0.5.0 - 2026-10-24
- `qso-engine`: automazione dei QSO (risponde ai CQ con novita'). Parte spenta e in prova a vuoto; un solo QSO attivo, tentativi per stazione, tetto di risposte di fila (si spegne), tetto giornaliero, dead-man senza dispositivi collegati, STOP TX la spegne. Registro delle decisioni con il motivo. API `GET/PUT /api/v1/automation`: dal telefono solo prova a vuoto o spegnimento, il modo reale solo dal PC con l'avviso confermato e `AURORA_ALLOW_TX=1`.
- Il motore JTDX annuncia `TxHalted` a ogni STOP TX (anche prima di conoscere JTDX).
- `qso-export`: ogni QSO registrato va nel log di Aurora e, se configurato, in ADIF su UDP (`AURORA_EXPORT_UDP`) o su file (`AURORA_EXPORT_FILE`).
- `GET /api/v1/station-info`: come e' avviata la stazione (sola lettura).
- Interfaccia: finestre (cascata, elenco, stazione, CQ) trascinabili in qualunque colonna o in basso e ridimensionabili, divisore tra colonne; disposizione ricordata. Elenco delle stazioni a sinistra come in JTDX (UTC, dB, DT, frequenza, messaggio, paese e distanza in km, righe colorate per tipo). Barra delle bande (solo visualizzazione). Aspetto di vetro traslucido con sfondo luminoso.
- Impostazioni a schede: Colori (le 17 categorie di JTDX piu' la risposta automatica, valori di partenza del tema scuro di JTDX), Finestre, Avvisi sonori, Trasmissione, Log esterni, Collegamenti. Pagina Automazioni.
- Comandi di trasmissione: CQ (TriggerCQ di JTDX, provato dal vivo: il bool a `true` abilita Tx), messaggio libero (13 caratteri; con invio solo a trasmissione aperta) e frequenza audio di trasmissione. API `commands/cq`, `commands/free-text`, `commands/tx-frequency`; cio' che trasmette richiede `AURORA_ALLOW_TX=1` e una via consentita. Pannello Trasmissione nell'interfaccia.
- Stato: stazione DX, rapporto, frequenze Tx/Rx e messaggio in trasmissione da JTDX; pannello con Tx1-Tx6 previsti (si accende quello in uso).
- Etichette complete come i colori di JTDX: zona CQ e ITU (anche per banda), griglia per banda, prefisso (WPX), nuova stazione, gia' lavorata.
- Finestre comprimibili con doppio clic sul titolo (la cascata si riduce alla sola barra).
- L'interfaccia compilata si serve da Aurora (`AURORA_UI_DIR`) anche sulla rete locale, per l'uso da smartphone.
- Cambio banda: `rig-control` comanda la radio via OmniRig (condiviso con JTDX, che lo usa come CAT), `POST /api/v1/commands/band` con le frequenze FT8 predefinite, mai in trasmissione; barra delle bande cliccabile. Si attiva con `AURORA_RIG=omnirig`. Provato dal vivo (15 m -> 20 m -> 15 m).
- Cambio modo FT8/FT4 (si preme il pulsante di JTDX con l'accessibilita' di Windows, `POST commands/mode`), frequenza Rx impostabile (`commands/rx-frequency`).
- Spettro con i colori di JTDX (blu, giallo, bianco) e le due barre verde (Rx) e rossa (Tx) trascinabili; clic sposta Rx, Maiusc+clic sposta Tx.
- Linguetta piccola a destra: rosso lampeggiante = trasmissione in onda, verde = ascolto. Barra delle bande filtrabile dalle impostazioni, banda in uso ben evidente.
- Statistiche del log (premi DXCC, zone CQ e ITU, griglie, prefissi, paesi mancanti), regole dell'automazione salvate.
- Simulatore e test senza nominativi reali.
- Test dell'interfaccia: cartelle temporanee uniche nei test e2e.

## 0.4.0 - 2026-10-24
- Cascata: contrasto automatico che segue il rumore di fondo.
- `dxcc`: paese e zone dei nominativi da `cty.dat` (prefissi piu' lunghi, eccezioni `=CALL`, `/P` e simili, `/MM` senza paese).
- Novita' sui decode: paese di chi trasmette e etichette NUOVO DXCC, DXCC NUOVA BANDA, NUOVA ZONA, NUOVA GRIGLIA, calcolate dai QSO gia' fatti (log ADIF di JTDX) e aggiornate a ogni QSO chiuso. Senza log o senza banda nota restano solo le etichette CQ.
- Nuove variabili: `AURORA_CTY_PATH`, `AURORA_WORKED_ADIF`; file mancanti non fermano Aurora.
- Interfaccia: pannello "CQ e novita'", paese sotto ogni messaggio, avvisi sonori (spenti all'inizio, suono diverso per nuovo paese e altre novita', volume ricordato).

## 0.3.0 - 2026-10-24
- Collegamento reale a JTDX 2.2.159: `udp-hub` (ripetitore del flusso UDP, inoltro identico a GridTracker2 e comandi di ritorno), `engine-jtdx` (Status, Decode e QSO negli eventi di Aurora; Reply e HaltTx verso JTDX).
- **Trasmissione chiusa per impostazione predefinita** (`AURORA_ALLOW_TX=0`): un Reply fa trasmettere JTDX davvero. HaltTx e STOP TX funzionano sempre.
- `audio-spectrum`: cascata dall'ingresso audio (`AURORA_AUDIO_DEVICE`).
- `udp-bridge`: Heartbeat di JTDX senza revisione, comando Replay; test con pacchetti reali anonimizzati.
- Documentazione: mappa dei flussi UDP (JTDX, GridTracker2, Log4OM2), guida al collegamento, esiti del reverse con REA e Ghidra.

## 0.2.0 - 2026-10-24
- Core: `aurora-core` (tipi, bus di eventi, trait `Engine`), `engine-sim` (stazione simulata), `logbook` (SQLite, duplicati, ADIF), `auth` (associazione dispositivi con token a hash e blocco anti-forza-bruta), `remote-api` (API v1, WebSocket, OpenAPI), programma `aurora`.
- Interfaccia: React 19 + TypeScript 7 + Vite 8, tema Notte radio, cascata WebGPU con ripiego WebGL2, pagina Live, associazione del dispositivo, installazione come app (PWA).
- Script `avvia-sviluppo.ps1` e `associa-telefono.ps1`.
- Reverse di `jtdx.exe` con REA + Ghidra: conferme su server UDP e Reply (vedi `docs/fase0-rapporto.md`).

## 0.0.2 - 2026-10-24
- `udp-bridge`: decodifica e codifica del protocollo UDP di JTDX.
- Strumenti di prova `udp_capture`, `udp_send`, `audio_tone`.
- Bozza dell'inventario delle funzioni di JTDX e guida alle prove manuali.

## 0.0.1 - 2026-10-24
- Struttura iniziale del repository e specifica di design.
