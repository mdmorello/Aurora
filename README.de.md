# Aurora — Multimode Ham Radio Station

[![Download](https://img.shields.io/github/downloads/wifi75/Aurora/total?label=Download&color=2ea44f&logo=github)](https://github.com/wifi75/Aurora/releases)
[![Virenfrei](https://img.shields.io/badge/Virenfrei-0%20Treffer-2ea44f?logo=virustotal&logoColor=white)](https://www.virustotal.com/gui/file/863f1515768af8a8d025c28edd7cf228e744abaa07862b547093f40dab6a3c17)
![Visite](https://visitor-badge.laobi.icu/badge?page_id=wifi75.Aurora&left_text=Visite&left_color=%23555&right_color=%238e7bff)
[![Spenden](https://img.shields.io/badge/Spenden-PayPal-00457C?logo=paypal&logoColor=white)](https://www.paypal.com/donate/?hosted_button_id=MY55Q6GDQEH8L)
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

*Für Aurora, meine Tochter: das Licht, nach dem dieses Programm benannt ist.* ♥

[English](README.md) · [Italiano](README.it.md) · **Deutsch** · [Français](README.fr.md) · [Español](README.es.md) · [Português](README.pt.md)

🌐 **[Webseite](https://aurora.iu3wjq.com/de/)**

📘 **Handbuch:** [PDF-Handbuch (Deutsch)](https://aurora.iu3wjq.com/manuals/aurora-manual-de.pdf) · [Online-Anleitungen](https://aurora.iu3wjq.com/de/docs/) · in Aurora: Menü **Anleitung** (`#/guida`).

> 🙏 **Besonderer Dank an ON7KEC (Luc)**: Sein Einsatz, jede Version gründlich zu testen, zusammen mit seinen Ideen, seiner Hilfe, seinen Tipps und der Fehlersuche, ist eine große Hilfe, Aurora dahin zu bringen, wo es heute steht. Siehe [SOSTENITORI.md](SOSTENITORI.md).

> ### Aurora herunterladen
> [![Download](https://img.shields.io/badge/Download-Aurora--Setup.exe-1E90FF?logo=windows&logoColor=white)](https://github.com/wifi75/Aurora/releases/latest/download/Aurora-Setup.exe) [![Download](https://img.shields.io/badge/Download-Aurora--Linux--x86__64.AppImage-FCC624?logo=linux&logoColor=black)](https://github.com/wifi75/Aurora/releases/latest/download/Aurora-Linux-x86_64.AppImage) [![Download](https://img.shields.io/badge/Download-Aurora--Linux--amd64.deb-A81D33?logo=debian&logoColor=white)](https://github.com/wifi75/Aurora/releases/latest/download/Aurora-Linux-amd64.deb) [![Download](https://img.shields.io/badge/Download-Aurora--macOS.dmg-000000?logo=apple&logoColor=white)](https://github.com/wifi75/Aurora/releases/latest/download/Aurora-macOS.dmg) [![latest](https://img.shields.io/github/v/release/wifi75/Aurora?label=latest)](https://github.com/wifi75/Aurora/releases/latest)
>
> Version 0.11.284 wurde mit [VirusTotal](https://www.virustotal.com) (rund 70 Virenscanner) und Windows Defender geprüft: kein Virenscanner meldet etwas ([Ergebnis](https://www.virustotal.com/gui/file/863f1515768af8a8d025c28edd7cf228e744abaa07862b547093f40dab6a3c17)).
>
> **[Windows-Installer (neueste Version)](https://github.com/wifi75/Aurora/releases/latest/download/Aurora-Setup.exe)** · [Seite der neuesten Version](https://github.com/wifi75/Aurora/releases/latest)
>
> [![Linux](https://img.shields.io/badge/Anleitung-Linux-E95420?logo=ubuntu&logoColor=white)](https://github.com/wifi75/Aurora/blob/main/docs/linux.de.md)
>
> 🐧 **[Linux (vom Autor nicht getestet, ohne Support): AppImage, .deb oder Bauen mit einem Befehl](https://github.com/wifi75/Aurora/blob/main/docs/linux.de.md)**
>
> 🍓 **[Raspberry Pi / ARM 64-Bit: Aurora-Linux-aarch64.AppImage und Aurora-Linux-arm64.deb](https://github.com/wifi75/Aurora/blob/main/docs/raspberry.de.md)** — empfohlen: Raspberry Pi 5 mit 4 GB oder mehr; der Pi 4 ist am Limit; 64-Bit-System erforderlich. Noch nicht auf einem echten Raspberry Pi getestet.
>
> 🍎 **[macOS (vom Autor nicht getestet, ohne Support): Aurora-macOS.dmg für Apple Silicon und Intel](https://github.com/wifi75/Aurora/releases/latest/download/Aurora-macOS.dmg)** — nicht von Apple signiert: beim ersten Start Rechtsklick › Öffnen (oder `xattr -cr /Applications/Aurora.app`). Für CAT Hamlib mit `brew install hamlib` installieren. Updates werden wie unter Windows in der App installiert („Installieren und neu starten“): Aurora in Programme lassen, nicht aus dem .dmg öffnen; beim ersten Start nach einem Update kann macOS erneut nachfragen, weil Aurora nicht von Apple signiert ist.

Eine neuartige Multimode-Amateurfunkstation (FT8, FT4, JT65, JT9, JT4, Q65, MSK144, FST4, FST4W, WSPR, JTTY, PSK31/PSK63, RTTY, CW, Olivia, Contestia, SSTV, WEFAX (Wetterkarten, nur Empfang) und Satelliten): eindrucksvolle Oberfläche, QSO-Automatisierung und Fernsteuerung per Smartphone. Sie hat eine eigene Engine zum Dekodieren und Senden; Aurora ist Gehirn, Motor und Bildschirm.

Konzept und Entwicklung: Tiziano Cassone (IU3WJQ)

## Stand

Version 1.6.16: eigene Multimode-Engine (FT8, FT4, JT65 A/B/C, JT9, JT4 A–G, Q65, MSK144, FST4, FST4W, WSPR und JTTY) mit Empfang und Senden, CAT für alle Funkgeräte und Anzeige des Funkgeräts, dazu Seiten für PSK31/PSK63, RTTY, CW, Olivia, Contestia (und SSB für Log und Phone-Contests), SSTV und Satelliten.

- **1.6.16**: RTL-SDR-Empfänger als BETA (Einstellungen › SDR (Beta), ab Werk aus, noch nicht mit einem echten Stick getestet: Tester willkommen); SSTV: neuer Modus MP73; WSPR: richtiges Land des Senders; Cat4OM: VFO B in der Anzeige des Funkgeräts (#196); Telefon: Kopplung bleibt, wenn der Browser das Cookie verliert; besser lesbarer gewählter Menüpunkt und farbige Zeilen; kleinere Fehlerbehebungen.
- **1.6.15**: neue Option „Kompakte Zeilen“ (Einstellungen › Darstellung › Liste und Einheiten, ab Werk aus) für niedrigere Meldungslisten ohne Trennlinien; fünf neue einfache Seiten der Anleitung (erste FT8-Verbindung, Funkgerät anschließen, erstes SSTV-Bild, Glossar, besser sehen und hören) und Korrekturen der Anleitung; der Text des Makrobefehls <TUNE> sagt, wie er wirklich funktioniert; kleinere Fehlerbehebungen.
- **1.6.14**: FT8: Doppelklick auf eine DXpedition-Zeile „A RR73; B <DX> rpt“ ruft den DX zwischen < >, wie WSJT-X (#193); die Bandaktivität behält die letzte Meldung der QSO-Station bei eingeschaltetem „QSO-Meldungen nur im RX-Fenster“ (#193); neue Seite der Anleitung „Mein erstes CW-QSO“ und einfachere Seiten zu Makros und CW; Log: leere Spalte Land aus cty.dat gefüllt; kleinere Korrekturen.
- **1.6.13**: Bandaktivität: die gerufene Station verschwindet nicht mehr aus der Liste (#193); FT8: Meldungen mit /R werden außerhalb von Contests wie in WSJT-X verworfen (#193); lesbarer Text auf Zeilen, die ein verbundenes Programm einfärbt; SSTV: aufgeräumter Bildbetrachter, „Neu / Alles löschen“ mit Bestätigung, Frequenz des aktuellen Bandes statt immer 20 m, FSK-ID am Ende auch in langsamen Modi, 17 neue Beispielbilder; kleinere Fehlerbehebungen.
- **1.6.12**: Frequenzversatz für Transverter (Radio-Einstellungen, ab Werk aus); NAVTEX nur Empfang auf der Seite der Textmodi (#191); FT8: falsche Dekodierungen „CQ RUFZEICHEN/R LOCATOR“ werden wie in WSJT-X verworfen (#193); SSTV-Vorschau in Senden wird nach der Rückkehr von Empfangen neu gezeichnet (#189); kleinere Fehlerbehebungen.
- **1.6.11**: Leichterer Wasserfall auf PCs mit wenigen Prozessoren: bei „Langsamer PC“ oder wenn der Wasserfall hinterherhinkt wird er sparsamer berechnet, die Dekodierung erhält immer das ganze Audio (#186); kleinere Korrekturen.
- **1.6.10**: SSTV, Registerkarte Senden mit dem Layout von Empfangen: große Vorschau, Streifen mit Spektrum und Wasserfall darunter, verschiebbare Bereiche und „Anordnung zurücksetzen“ (#189); Anleitung aktualisiert; kleinere Korrekturen.
- **1.6.9**: Satelliten: Doppler verstellt das Funkgerät bei geschlossener Seite nicht mehr (#190); automatisches FM-Daten nur auf 144,500 (#188); SSTV, Registerkarte Senden: Schaltfläche „Originalgröße“ (#189); Supportpaket mit den Einstellungen der Sequenz (#182); kleinere Korrekturen.
- **1.6.8**: SSTV, Registerkarte Senden: „+ Empfangenes Foto“ nimmt immer das zuletzt empfangene Bild; größere Vorschau der Komposition auf breiten Bildschirmen (#189); kleinere Fehlerbehebungen.
- **1.6.7**: nur das RX-Fenster behält die Meldungen des DX an andere, Bandaktivität und Telefon wie in 1.6.5 (#173); Meldungen an uns mit zusammengesetzten Rufzeichen erkannt; Sendefenster: „Gearbeitet/✔“ nach jedem QSO aktualisiert, Bestätigungen per QSL-Karte ohne Club Log, stabileres LoTW-Zeichen (#187); Split-Anleitung korrigiert; keine falschen „Absturz“-Pakete unter Windows; kleinere Korrekturen.
- **1.6.6**: RX-Fenster: Zeilen der gerufenen Station an andere verschwinden nicht mehr bei unserer nächsten Aussendung (#173); Sendefenster: das „LoTW“-Zeichen des DX kommt nur aus der ARRL-Liste und nur für den Absender (#187); „FM-Daten auf FM-Frequenzen“: die SSTV-Anruffrequenzen 144.500 und 432.500 MHz zählen als FM (#188); kleinere Fehlerbehebungen.
- **1.6.5**: Option, ab Werk aus, um im Sendefenster zu sehen, ob der DX LoTW nutzt und ob er schon gearbeitet oder bestätigt ist (#187); Option, ab Werk aus, um im Pile-up nur mit dem Tx/Rx-Split-Schalter weiterzurufen (#182); keine falschen „Absturz“-Pakete mehr nach einem Update; sparsamer bei CPU und Speicher.
- **1.6.4**: Mit „Split: Rig“ sendet Aurora in diesem Durchgang nicht, wenn das Funkgerät den Split nicht annimmt (Hinweis „Sendung abgebrochen: Split nicht übernommen“), und versucht es im nächsten erneut; mit Hamlib wird auch geprüft, ob das Funkgerät wirklich im Split ist.
- **1.6.3**: Klick auf die Frequenzziffern oben rechts zum Eintippen der Frequenz, Mausrad auf der Ziffer (Option, ab Werk aus); Option, ab Werk aus, die das Funkgerät beim Wechsel zu einem Digitalmodus auf USB-Daten stellt, mit Hamlib und TCI (#173).
- **1.6.2**: Das RX-Fenster behält seine Zeilen (#173); Lorenzo schließt sich beim Abhaken und wird mit dem X nur ausgeblendet, sofort wieder offen; Schalter „nicht bestätigt = neu“ im Filter der Bandaktivität (#183); die Bandaktivität leert sich mit Split nicht mehr (#185); stabile Rufzeichenkarte und optionale Richtungsschätzung aus der Landesmitte (#184); Split und TCI vor dem Senden geprüft; Wait and Call bleibt nach einem QRM-Stopp gespannt, „DE <Call> 73“ startet den Anruf, QRZ mit Richtung, optional Tx bis 73 für MSK144/Q65. Mit automatischen Tests geprüft, noch nicht in der Luft.
- **1.6.1**: Lorenzo öffnet sich beim Anhaken, die Erde lässt sich mit dem Mausrad verkleinern, verschiebbares Fenster, aufgeräumte Leiste, Radar und Übersicht im freien Bereich, Radarstrahl dreht sich immer; Wasserfall im Kompatibilitätsmodus (ohne Grafikkarte), wenn WebGPU und WebGL2 nicht gehen (#182).
- **1.6.0**: Lorenzo – Ham Radio Alert, optionales Hinweisfenster (ab Werk aus) mit NASA-Erde, Strahlradar und Diplom-Übersicht, Gesucht- und Ignorierlisten, Regeln je Hinweisart für Ton, Sprache, Popup und Telefon, US-Staaten und kanadische Provinzen, Bandaktivität und Sonnenindizes; FM-Daten automatisch auf FM-Frequenzen (Option, #180); die drei CQ-Tasten von Tx6 sind änderbar; der Wasserfall versucht es von selbst erneut, statt aus zu bleiben (#182). Mit automatischen Tests geprüft, noch nicht im Funkbetrieb.
- **1.5.9**: Die Sendekarte des SSTV zeigt Spektrum und Wasserfall des gesendeten Signals; Ansicht „Gereinigt“ live beim Empfang und reaktionsschnelleres analoges Abstimmdiagramm; der Empfang endet sofort mit dem Signal; „Speichern“ des gereinigten Bildes korrigiert; SSTV-Felder am Raster und breiteres Seitenmenü; FM und FM-Daten ins Funkgerät schreiben (#180); Hinweis „kein Funkgerät verbunden“ nur einmal (#179); Filtermenüs des Clusters wieder sichtbar; HamDRM-Ausgang 1,5 dB stärker. Mit automatischen Tests geprüft, noch nicht auf Sendung.
- **1.5.8**: optionaler POTA-Selbstspot für Aktivierer; bei der POTA-Jagd kann eine Station, die den Park gewechselt hat, erneut gerufen werden; Rufzeichenfarben von JTAlert und tolerantere UDP-Anfragen. Mit automatischen Tests geprüft, noch nicht im Feld.
- **1.5.7**: Abstimmanzeige für digitales SSTV (HamDRM) mit Spektrum, Wasserfall und Pilotmarkierungen; SSTV-Menü und Inhalt bei breitem Fenster zentriert; Ansicht «Sauber» korrigiert; Miniaturleisten mit kleinen Pfeilen; eingeschaltete Schalter besser sichtbar; AUTO des Eingangspegels steigt auch bei sehr geringer Lautstärke.
- **1.5.6**: SSTV-Seite mit einem einzigen Seitenmenü (Senden | Empfangen, Frequenz in kHz, Modus, Ansicht, Senden), eine Statuszeile, Bild in 4:3, verschieb- und größenveränderbare Bereiche mit «Anordnung zurücksetzen», Empfang immer an; CI-V-Adresse auch hexadezimal (B2, B2h, 0xB2).
- **1.5.5**: SSTV-Editor mit Makros, Ebenen per Ziehen sortieren, ausgeblendeten Ebenen und hineingezogenem Empfangsbild; übersichtlicheres SSTV-Abstimmhistogramm; SSTV-Sendeleiste in einer Zeile; digitales SSTV (HamDRM) kompatibel mit QSSTV und EasyPal, mit Empfangsanzeigen und erweiterten Optionen; CQ-Zusatz in FT8/FT4 mit drei Schnellwahlen; „QSO eingeben“ der Digimodes mit Zusatzfeldern, Speichern und Leeren; „Sauber“ in SSTV verdirbt keine guten Bilder mehr.
- **1.5.1–1.5.4**: QSL Manager in einem eigenen Fenster (zweiter Bildschirm); Nachrichtenkarten mit sichtbarem, anklickbarem Link; digitales SSTV nur auf IARU-R1-Frequenzen; beim Start ein Spendenplakat (höchstens 4 Mal, nie während TX oder QSO, nie auf dem Telefon). 1.5.3: signierte Nachrichten des Autors mit 20 Designs, Symbol, mehr Schaltflächen und „Nicht mehr zeigen“ (in Aurora und im Tray); SSTV-Log mit der richtigen Frequenz; WSPR/FST4W-Bandaktivität mit Filtern; Funkmodus vom Spot auch mit Cat4OM, TCI und OmniRig. 1.5.4: Die Update-Karte zeigt in Firmennetzen kein „Verbindung nicht privat“ mehr.
- **Station**: Nachrichtenliste wie in JTDX (Land mit Flagge, Entfernung, nach Typ gefärbte Zeilen, gerufenes Rufzeichen und Anrufe an dich hervorgehoben), WebGPU/WebGL2-Wasserfall mit verschiebbaren Rx/Tx-Balken, Tx1–Tx6 mit der QSO-Phase, Band- und Modusleiste (FT8/FT4) mit Umschaltung direkt auf der Seite.
- **Anruferwarteschlange**: Rechtsklick auf eine rufende Station reiht sie ein (Kennzeichnung «IN CODA» mit Platz); nach dem geloggten QSO antwortet Aurora dem Ersten in der Schlange; der Schalter «Risp. a tutti» reiht automatisch jeden ein, der dich ruft; «Canc DX» stoppt das Senden sofort. Nur mit der eigenen Engine.
- **Modi**: über die Auswahl FT8, FT4, JT65 (Untermodi A/B/C mit Mittelung über die Perioden, für EME), JT9, JT4 (A–G), Q65, MSK144 (5/10/15/30 s und «Sh»-Nachrichten), FST4 und FST4W (Perioden von 15 s bis 30 min), WSPR-2 (Bake mit Tx-Anteil), JTTY (Tastatur-zu-Tastatur in 4-GFSK mit 31,25 Baud, Frames von 1,888 s, mit den Schaltflächen Run / S&P / Chat und Makros F1-F8; Rufzeichen-Etiketten im Wasserfall, ein Klick setzt DX Call und wahlweise die Tx-Frequenz; ab WSJT-X 3.3.0), dazu die Seiten PSK31/PSK63, RTTY, CW, Olivia, Contestia, SSTV und Satelliten (Verfolgung, Doppler, Rotor); Schalter «JT65+JT9» zum gemeinsamen Dekodieren (nach einem Moduswechsel ein bis zwei Minuten einplanen); Fox/Hound (auch UltraFOX) mit Frequenzsprüngen und «Filtro» (dekodiert nur ±60 Hz um Rx, ±290 Hz in Hound, in FT8); SWL-Modus wie in JTDX. Stand und Gleichstand mit JTDX in `docs/2026-10-26-jt65-jt9.md` (Dokumentation auf Italienisch).
- **SSB und Phone-Contests**: SSB-Modus mit Dreispaltenansicht (Log, QSO-Eingabe in einer Zeile, DX-Cluster) und Phone-Contests; eine direkte Bandleiste mit den IARU-R1-Frequenzen.
- **Makros und Rotor**: Makroleiste mit Zahnrad, Zeilen Ctrl/Shift und wählbarer Schrift der Tasten; der Rotor ist kleiner und verschiebbar, und ein Klick auf die Windrose steuert ihn.
- **Contest-Log**: Das Contest-Log zeigt den gesendeten und empfangenen Austausch (Seriennummer, Staat oder Sektion) in zwei Spalten, die mit dem Stift gewählt werden; die Erststart-Anleitung zeigt keine Stationswarnungen mehr, solange man sie ausfüllt.
- **Supportpaket**: Das Paket, das Aurora an die Entwicklung schickt, enthält jetzt die an das Funkgerät gesendeten Befehle mit Antworten, Einstellungen und Status des Funkgeräts, PC, Audio, Fenster, die letzten Seitenfehler und eine Zusammenfassung des Logs (immer ohne persönliche Daten); bei Icom-Geräten ohne Datenmodus in Hamlib (IC-756PRO) nimmt Aurora das Gerät nicht mehr aus USB-D.
- **Icom IC-756PRO**: mit Hamlib steht das Gerät nach dem Neustart von Aurora nicht mehr auf VFO B (VFO B wird nicht mehr gelesen, wenn das Gerät nicht sagt, auf welchem VFO es steht).
- **QSO und Befehle**: Das PTT geht am QSO-Ende nicht mehr an und aus, wenn die letzte Nachricht des DX spät decodiert wird (eine begonnene Aussendung wird zu Ende geführt, wie bei WSJT-X), und die Schaltflächen des Fensters Befehle zeigen den ganzen unteren Rand.
- **Logger32**: Die Anleitung erklärt die UDP-Karte (Port 2237), wie man sie öffnet und wie man sie prüft.
- **RTTY**: Wahl «Diddle im Wartezustand» (standardmäßig an): Die RX/TX-Taste unten schaltet auch bei leerem Feld auf Senden und sendet das Diddle wie MMTTY und fldigi; in den Einstellungen abschaltbar.
- **CW per TCI**: neuer CW-Ausgang «TCI (CWX des Funkgeräts)» mit dem TCI-Befehl `cw_macros` (Flex, ExpertSDR).
- **WSPR und FST4W**: Bake mit Leistung, „Tx Pct“ und optionalem Hochladen der Spots zu WSPRnet, ab Werk aus. Alles unter Einstellungen › Betriebsarten › WSPR · FST4W; die Dekodier-Optionen von WSJT-X stehen unter Einstellungen › Betriebsarten › FT8 · FT4 › Dekodierung (und auf den Seiten JT65 · JT9 · FST4 und VHF · EME).
- **Bedienelemente wie in JTDX**: AutoSeq, 1 QSO, Risp B4, Bypassa, Salta Tx1, Periodo Tx, AutoTX, Abilita Tx, Tx/Rx Split, Tx/Rx-Frequenzen mit Kopieren, Canc DX; ein Doppelklick auf eine Nachricht setzt das DX, wählt die Nachricht zum Einstieg und schaltet Abilita Tx ein, sodass Aurora es im richtigen Durchgang ruft (Option «Doppelklick: Station anrufen» unter Einstellungen › Betriebsarten › FT8 · FT4 › Meldungen und Filter; ausgeschaltet wählt ein Doppelklick nur aus). AutoTX: Beim Einschalten geht auch Abilita Tx an, und nach einem QSO startet das CQ nur dann von selbst neu, wenn es an ist.
- **Senden**: CQ, freie Nachricht, Tx-Frequenz, vertikaler Pwr-Pegel, STOP TX immer aktiv (dezent in Ruhe, voll beim Senden); die Esc-Taste macht dasselbe (sie schaltet die Automatiken und Abilita Tx aus; AutoTX und AutoSeq bleiben, wie sie sind). Es gibt keine Option: Senden ist immer freigegeben (es bleiben STOP TX, die Obergrenzen und die standardmäßig ausgeschalteten Automatisierungen).
- **Automatisierungen**: Antworten auf CQ-Rufe mit Neuigkeiten; sie starten ausgeschaltet und im Probelauf ohne Senden, mit Obergrenzen, Dead-Man und STOP.
- **Einstellungen nach Thema**: ein Baum mit fünf Familien (Station, Betriebsarten, „Log, Cluster und Dienste“, Aussehen und Hinweise, Zugang und Hilfe) plus der Infoseite, mit Seiten wie Funkgerät (CAT und PTT), Wasserfall, Ablauf, Log und Dienste und Verbundene Programme; Suche über alle Einträge, Fehler direkt am Feld.
- **Acht Sprachen** (Italienisch, Englisch, Deutsch, Französisch, Spanisch, Portugiesisch, Niederländisch, Russisch) und ein Tooltip an jedem Bedienelement.
- **Hilfe und Statistik**: kurze In-App-Hilfe in sieben Sprachen; Statistikseite mit Diplomen, QSOs pro Band und fehlenden Ländern; deine gesendeten Nachrichten erscheinen als `Tx`-Zeilen.
- **DX-Cluster, Uhr, Log**: DX-Cluster-Fenster (öffentliche oder eigene Telnet-Server; sind alle ausgefallen, Spots aus dem Web von DX Summit oder HamQTH; Doppelklick = das Funkgerät geht auf die Frequenz des Spots; Split DX: mit «UP 5», «5UP» oder «QSX» im Kommentar stellt der Doppelklick das Funkgerät auf Split mit VFO B; Spalte Modus auch für CW und SSB, aus dem IARU-Bandplan Region 1, wenn der Kommentar es nicht angibt), NTP-Client mit Uhrenanzeige, schreibgeschütztes Log-Fenster von Log4OM2.
- **Stationswerkzeuge**: Eingangspegel des Audiosignals mit Regler und AUTO auf der Windows-Aufnahmelautstärke, Verlauf der empfangenen Nachrichten (30 Tage, durchsuchbar), Cluster-Spots im Wasserfall, automatische Diagnose (Uhr, Audio, Rufzeichen), Ausbreitungsseite mit PSK Reporter und hamqsl.com (**ab Werk an, abschaltbar**) und Karte der QSOs und empfangenen Stationen.
- **DX-Karte** (wie GridTracker): 15 Hintergründe, automatische Nachtkarte, Grauzone mit Dämmerung, Sonne und Mond, verblassende Stationen auf Sendung, animierte Bogenlinien, gearbeitete und bestätigte Felder nach Band und Betriebsart, Klick zeigt Feld, Entfernung, Land und CQ/ITU-Zonen; abtrennbar.
- **Funkgerät**: Anzeige des Funkgeräts oben mit erweiterter Anzeige (zweites VFO, Instrumente, PRE/ATT, AGC, NB/NR/Notch, Verstärkungen, RIT/XIT), jeder Eintrag unter Einstellungen › Station › Funkgerät (CAT und PTT) einschaltbar; der Wasserfall folgt der per CAT gelesenen Filterbreite des Funkgeräts; ein verwaister rigctld beendet sich selbst; unter Windows lädt „Hamlib wiederherstellen“ rigctld neu, wenn der Virenscanner es entfernt.
- **DXpeditionen**: NG3K-Kalender (Online-Dienste, standardmäßig aus) neben den CQs: in der Luft, jetzt gehört, kommende und Verlauf; neben dem Land der QSL-Weg (LoTW, OQRS, Manager).
- **Einstellungen**: Baum aus Familien und Seiten mit Suche, «?» mit Erklärung zu jedem Eintrag, Infoseite (Version, Autor, Lizenz, Links). Sie öffnen sich nur am PC, auf dem Aurora läuft (Programmfenster oder localhost), nicht von einem Telefon oder einem anderen Gerät, das mit der IP-Adresse verbunden ist.
- **Smartphone**: PWA im selben Netzwerk, mit der Stationsseite in Reitern und fingergroßen Schaltflächen (Bildschirme bis 640 px); Kopplung mit Code (Gültigkeitsdauer legst du fest) oder Zugang ohne Code zum Testen.
- **Logs und Integrationen**: direkter Upload zu Wavelog/Cloudlog, ClubLog, QRZ.com und LoTW (TQSL); UDP-Integrationen mit Multicast und Optionen je Programm, N1MM-XML; ADIF-Exportseite mit „Speichern unter“.
- **Aus WSJT-X 3**: a7/a8-Dekodierung und Multithread-FT8, Wait and Reply/Call, automatischer Bandwechsel, Vollduplex, Fox-Prüfung (OTP), Sendesperre per UDP, Stopp bei hohem SWR, nicht kodierbare Nachrichten gesperrt, Filter wie WSJT-X 3, Hamlib 4.7.2.
- **OmniRig und Cat4OM**: OmniRig wird wie bei WSJT-X direkt über COM gesteuert (kein PowerShell, kein «Zugriff verweigert», schnelleres PTT); natives Cat4OM, Aurora und Log4OM steuern dasselbe Funkgerät gleichzeitig (Gruppe und Port werden vom Verwaltungsport 17300 selbst gefunden, wie bei Decodium) (Einstellungen › Station › Funkgerät (CAT und PTT)); Split Rig/Fake It auch mit OmniRig und TCI; einstellbare Tx-Verzögerung (0-0,5 s); ist der COM-Port belegt, nennt Aurora das Programm, das ihn hält.
- **Decoder an WSJT-X 3.3 angeglichen**: FT8 (Vorrang der Rx-Frequenz, OSD 4 für QSO-Antworten, A-priori für /P und zusammengesetzte Rufzeichen), FT4 (Kandidatensuche von WSJT-X), Q65 (Mittelung mit der QSO-Liste, Driftkorrektur) JT65/JT9 (WSJT-X-Schwellen, Rx-Fenster), MSK144, FST4/FST4W und WSPR.
- **JTTY** (ab WSJT-X 3.3.0): Tastatur-zu-Tastatur-Chat in 4-GFSK mit 31,25 Baud und Frames von 1,888 s, unter den Digimodi, mit den Schaltflächen Run / S&P / Chat und Makros F1-F8. Die Rufzeichen von CQ und «CALL:» erscheinen als Etiketten im Wasserfall; ein Klick setzt DX Call und, wenn gewünscht, die Tx-Frequenz. Muss noch auf Sendung mit WSJT-X 3.3.0 getestet werden; der Empfänger ist vereinfacht.
- **Angleichung an WSJT-X 3.3.0 Beta 11**: WSPR (zuverlässigeres OSD und ein fünfter Schritt bei der Rückgewinnung schwacher Signale), TCI (robustere Split-Behandlung) und Q65 EME mit Cabrillo aus dem ADIF-Log.
- **„Offene Bänder“**: PSK Reporter in Echtzeit über eine verschlüsselte Verbindung (TLS, ab Werk an, abschaltbar unter Einstellungen › Online-Dienste), Azimut-Spalte in jeder Zeile, automatische Neuverbindung, wenn der Server verstummt, und Namensnennung von PSK Reporter mit Link zu pskreporter.info.
- **Installer in sieben Sprachen** (Italienisch, Englisch, Deutsch, Französisch, Spanisch, Portugiesisch, Niederländisch); die Oberfläche gibt es in acht Sprachen: Niederländisch und Russisch sind erste Fassungen, die noch geprüft werden.
- **Anzeige und Cluster**: Funkanzeige im Stil Yaesu FT-2000 und Icom IC-7610; NG3K-DXpeditionen im DX-Cluster in einer Farbe deiner Wahl hervorgehoben; Live-Vorschau des Wasserfalls in den Einstellungen; Absturzdiagnose immer aktiv.
- **Contest (Beta)**: eigene Seite mit 23 FT8/FT4- und VHF-Contests (Regeln und jährliche Daten) plus einem «Personalizzato», das du selbst einrichtest, Contest-Ablauf wie WSJT-X, Dupes, Punkte, Multiplikatoren und Prognose live, Kategorie und Operatoren, Log mit Cabrillo, EDI und ADIF.
- **Contests in Textmodi (RTTY, PSK, CW)**: 90 noch veranstaltete Contests, jeder eine lesbare `.contest`-Datei mit den Regeln seiner Ausschreibung (`[Score]`, dazu ein abgeschottetes `[Script]` für Sonderfälle) und seinen Makros; Punktestand, Dupes, fehlende Multiplikatoren und Wert eines Rufzeichens schon beim Tippen; Contest als .zip importieren und exportieren zum Teilen. Befehle wie `<PREVNRS>` und `<QSOBEFORETIME>` kommen aus dem Contest-Log; Aurora startet nie externe Programme (`<EXEC:...>` wird entfernt). Tägliche automatische Sicherung von Einstellungen, Log, Makros und Contests in `copie-automatiche` (die letzten 28).
- **UltraFOX**: eigene Rust-Implementierung mit dem Polarcode AQP-127 (Implementierung von Tiziano Cassone IU3WJQ; Tabellen und Algorithmus von Nico Palermo IV3NWV, mit seiner Erlaubnis verwendet), kompatibel mit SuperFox von WSJT-X (Senden und Empfang). Experimentell.

Was fehlt: `docs/mancante.md`. Ergebnisse der Tests mit JTDX: `docs/fase0-rapporto.md` (Dokumentation auf Italienisch).

## Installation (Windows)

Der einfachste Weg: der Installer `Aurora_X.Y.Z_x64-setup.exe` (Programm mit Tray-Symbol, Start mit Windows und signierte Updates). Wie man installiert, wo die Daten liegen und wie man ein Release erstellt: `docs/installer-windows.md` (Dokumentation auf Italienisch).

**Voraussetzungen** (Richtwerte, werden noch geprüft): Windows 10 oder 11, 64 Bit. Minimum für FT8 und CW mit einem Kanal: Prozessor mit 2 Kernen und 4 GB Arbeitsspeicher. Empfohlen für BIGScan (Dekodierung des ganzen Bandes) und CW mit dem breiten 1000-Hz-Filter auf einem vollen Band: 4 Kerne und 8 GB. Gemessen auf einem aktuellen Desktop-Prozessor brauchen die CW-Empfänger etwa 2 % eines Kerns und BIGScan mit 30 CW-Stationen etwa 14 % (`docs/prestazioni-cw.md`); auf langsamen oder heiß werdenden PCs reduziert Energiesparen BIGScan von selbst (Anleitung, „Langsamer PC oder einer, der heiß wird“).

## Schnellstart (Windows)

```
.\scripts\avvia-sviluppo.ps1 -Motore
```

Startet den Core (Port 8787) und die Oberfläche (Port 5173) in einem einzigen Tab von Windows Terminal; mit `-Motore` nutzt es Auroras eigene Engine auf der Soundkarte (`-Audio "USB Audio"` zur Auswahl). Öffne die Seite **über die IP-Adresse des PCs** (zum Beispiel `http://192.168.1.225:8787`), nicht über `localhost`: es ist dieselbe Adresse, die das Smartphone verwendet.

Für den Wasserfall setze `AURORA_AUDIO_DEVICE` (Teil des Namens des Audioeingangs, zum Beispiel `USB Audio`): ohne bleibt der Wasserfall leer.

Um die gebaute Oberfläche vom Core aus auszuliefern (ohne Entwicklungsserver): `cd app && npm run build`, dann Aurora mit `AURORA_UI_DIR=app\dist` und `AURORA_BIND=0.0.0.0:8787` starten.

### Ein Smartphone verbinden

```
.\scripts\associa-telefono.ps1 -Porta 8787
```

Zeigt einen 8-stelligen Code und einen QR-Code; der Code gilt so lange, wie du es unter Einstellungen › Zugang und Hilfe › Smartphone festlegst (Standard 10 Minuten), ist einmalig verwendbar und sperrt sich nach fünf falschen Versuchen. Kein Passwort: Der Zugang gilt pro gekoppeltem Gerät und wird in der Liste widerrufen.

Während der Tests kann der **Zugang ohne Code** eingeschaltet werden (Einstellungen › Zugang und Hilfe › Smartphone oder `AURORA_OPEN_ACCESS=1`): Er gilt nur für Geräte im Heimnetz, nie für das Internet oder Proxys, und lässt sich am PC jederzeit ausschalten.

### CAT: das Funkgerät für alle Modelle

Unter Einstellungen › Station › Funkgerät (CAT und PTT) wählst du, wie das Funkgerät gesteuert wird (Frequenz, Modus, PTT, Split): **Hamlib** über `rigctld` (über 300 Modelle, die Standardwahl) OmniRig (direkt über COM) oder das native Cat4OM; auch TCI, FT-991 Link und Ham Radio Deluxe (HRD Rig Control). Benannte Profile, Erkennung des Funkgeräts und Echtzeitstatus. Anleitung für Anwender und Tests mit echtem Funkgerät in `docs/cat-radio.md` (Dokumentation auf Italienisch).

## Konfiguration

Umgebungsvariablen (vollständige Liste in `.env.example`): `AURORA_BIND`, `AURORA_DATA_DIR`, `AURORA_UI_DIR`, `AURORA_ENGINE` (`native` / `sim`), `AURORA_UDP_LISTEN`, `AURORA_UDP_FORWARD`, `AURORA_AUDIO_DEVICE`, `AURORA_HISTORY_DAYS`, `AURORA_CTY_PATH`, `AURORA_WORKED_ADIF`, `AURORA_RIG` (`none`, `omnirig`, `hamlib`), `AURORA_RIGCTLD`, `AURORA_EXPORT_UDP`, `AURORA_EXPORT_FILE`, `AURORA_TX_POWER`, `AURORA_PAIR_TTL_SECS`, `AURORA_OPEN_ACCESS`, `AURORA_TRUST_LOCAL`, `AURORA_AUTO_*`.
Die Anzeigeeinstellungen (Farben, Filter, Sprache, Bänder, Makros) liegen im Browser; Frequenzen, Zeitplan, Automatisierungsregeln, Codedauer und Funkgerät (`radio.json`: Modell, Port, Profile) liegen in `data/`.

## Struktur

```
core/crates/   aurora-core  udp-bridge  udp-hub  engine-jtdx  engine-sim
               dxcc (cty.dat)  audio-spectrum  logbook  qso-engine  qso-export
               rig-control  auth  remote-api  aurora
app/src/       pages  components  settings  lib  i18n  render  state  api
scripts/       avvia-sviluppo.ps1  associa-telefono.ps1
docs/          Spezifikation, Pläne, Berichte, API, mancante.md (auf Italienisch)
```

## Dokumentation (auf Italienisch)

- Spezifikation: `docs/2026-10-24-aurora-design.md` · API: `docs/api.md` · UDP-Datenströme: `docs/udp-flussi.md`
- Pläne: `docs/2026-10-24-aurora-piano*.md` · Berichte: `docs/fase0-rapporto.md`, `docs/piano2-rapporto.md`, `docs/piano3-rapporto.md`, `docs/piano4-rapporto.md`
- Was fehlt: `docs/mancante.md` · Projektgedächtnis: `memory.md` · Verlauf: `CHANGELOG.md`

<a id="sviluppo"></a>

## Entwicklung

```
cd core && cargo test --workspace      # 1686 Tests des Core
cd app && npm install && npm test      # 839 Tests der Oberfläche
cd app && npm run build                # Produktions-Build (tsc + vite)
cd core && cargo clippy --workspace --all-targets
```

Auf dem PC, auf dem Aurora läuft, werden die Core-Tests mit `--target-dir target/testrun` gestartet (sonst sperrt Windows `aurora.exe`).

## Aurora unterstützen

Aurora ist kostenlos und bleibt es. Wenn es Ihnen nützt und Sie die Entwicklung unterstützen möchten, können Sie mit PayPal spenden:

[![Spenden mit PayPal](https://img.shields.io/badge/Spenden_mit-PayPal-00457C?style=for-the-badge&logo=paypal&logoColor=white)](https://www.paypal.com/donate/?hosted_button_id=MY55Q6GDQEH8L)

Herzlichen Dank an alle, die bereits gespendet haben: Ihre Unterstützung zählt. Unterstützer, die es wünschen, werden in [SOSTENITORI.md](SOSTENITORI.md) genannt.

## Lizenz

Aurora ist freie Software und steht unter der **GNU General Public License Version 3** (`GPL-3.0-only`: die eigene Engine enthält Algorithmen aus JTDX und WSJT-X, die unter der GPL 3 stehen): vollständiger Text in [`LICENSE`](LICENSE). Copyright (C) 2026 Tiziano Cassone (IU3WJQ). Die Bibliotheken Dritter und ihre Hinweise stehen in [`THIRD-PARTY-NOTICES.md`](THIRD-PARTY-NOTICES.md) und [`docs/licenze-terze-parti.md`](docs/licenze-terze-parti.md) (Dokumentation auf Italienisch).

Wenn du Code oder Tabellen von Aurora in einem eigenen Projekt verwendest, bitte ich dich freundlich, mir das über ein Issue auf GitHub mitzuteilen und den Autor zu nennen: Tiziano Cassone IU3WJQ.

Wer Aurora weitergibt, auch verändert, muss dies unter derselben Lizenz tun und den Quellcode zur Verfügung stellen. Die in der Oberfläche enthaltenen Bibliotheken Dritter (`leaflet` für die Karte, Lizenz BSD-2-Clause, `world-atlas` und `topojson-client`, Lizenz ISC; die Hintergrundkacheln der Karte stammen von Esri und National Geographic, mit ihrer Quellenangabe auf der Karte, und die übrigen in `app/package.json` und `core/Cargo.toml` aufgeführten Abhängigkeiten) behalten ihre eigenen Lizenzen.

Erdkarten: NASA Earth Observatory (Blue Marble Next Generation, Black Marble), NASA-Bilder, frei nutzbar mit Quellenangabe; politische Karte von Aurora aus Daten von Natural Earth gezeichnet (gemeinfrei). Siehe [`docs/mappe.md`](docs/mappe.md) (auf Italienisch).

**Marken.** Aurora ist ein unabhängiges freies Softwareprojekt von Tiziano Cassone IU3WJQ. Es ist weder mit FlexRadio Systems verbunden noch von ihnen unterstützt oder anerkannt. FlexRadio™, SmartSDR™ und AURORA™ (der Name der Transceiver-Serie von FlexRadio) sind Marken ihrer jeweiligen Inhaber und werden nur zur Bezeichnung ihrer Produkte genannt.
