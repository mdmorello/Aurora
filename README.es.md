# Aurora — Multimode Ham Radio Station

[![Download](https://img.shields.io/github/downloads/wifi75/Aurora/total?label=Download&color=2ea44f&logo=github)](https://github.com/wifi75/Aurora/releases)
[![Sin virus](https://img.shields.io/badge/Sin%20virus-0%20detecciones-2ea44f?logo=virustotal&logoColor=white)](https://www.virustotal.com/gui/file/863f1515768af8a8d025c28edd7cf228e744abaa07862b547093f40dab6a3c17)
![Visite](https://visitor-badge.laobi.icu/badge?page_id=wifi75.Aurora&left_text=Visite&left_color=%23555&right_color=%238e7bff)
[![Donar](https://img.shields.io/badge/Donar-PayPal-00457C?logo=paypal&logoColor=white)](https://www.paypal.com/donate/?hosted_button_id=MY55Q6GDQEH8L)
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

*A Aurora, mi hija: la luz de la que este programa toma su nombre.* ♥

[English](README.md) · [Italiano](README.it.md) · [Deutsch](README.de.md) · [Français](README.fr.md) · **Español** · [Português](README.pt.md)

🌐 **[Sitio](https://aurora.iu3wjq.com/es/)**

📘 **Manual:** [manual PDF (español)](https://aurora.iu3wjq.com/manuals/aurora-manual-es.pdf) · [guías en línea](https://aurora.iu3wjq.com/es/docs/) · dentro de Aurora: menú **Guía** (`#/guida`).

> 🙏 **Un agradecimiento especial a ON7KEC (Luc)**: su empeño en probar a fondo cada versión, junto con sus ideas, su ayuda, sus consejos y su búsqueda de errores, es una gran ayuda para llevar Aurora a donde está hoy. Véase [SOSTENITORI.md](SOSTENITORI.md).

> ### Descargar Aurora
> [![Download](https://img.shields.io/badge/Download-Aurora--Setup.exe-1E90FF?logo=windows&logoColor=white)](https://github.com/wifi75/Aurora/releases/latest/download/Aurora-Setup.exe) [![Download](https://img.shields.io/badge/Download-Aurora--Linux--x86__64.AppImage-FCC624?logo=linux&logoColor=black)](https://github.com/wifi75/Aurora/releases/latest/download/Aurora-Linux-x86_64.AppImage) [![Download](https://img.shields.io/badge/Download-Aurora--Linux--amd64.deb-A81D33?logo=debian&logoColor=white)](https://github.com/wifi75/Aurora/releases/latest/download/Aurora-Linux-amd64.deb) [![Download](https://img.shields.io/badge/Download-Aurora--macOS.dmg-000000?logo=apple&logoColor=white)](https://github.com/wifi75/Aurora/releases/latest/download/Aurora-macOS.dmg) [![latest](https://img.shields.io/github/v/release/wifi75/Aurora?label=latest)](https://github.com/wifi75/Aurora/releases/latest)
>
> La versión 0.11.284 se analizó con [VirusTotal](https://www.virustotal.com) (unos 70 antivirus) y Windows Defender: ningún antivirus la detecta ([resultado](https://www.virustotal.com/gui/file/863f1515768af8a8d025c28edd7cf228e744abaa07862b547093f40dab6a3c17)).
>
> **[Instalador de Windows (última versión)](https://github.com/wifi75/Aurora/releases/latest/download/Aurora-Setup.exe)** · [Página de la última versión](https://github.com/wifi75/Aurora/releases/latest)
>
> [![Linux](https://img.shields.io/badge/Gu%C3%ADa-Linux-E95420?logo=ubuntu&logoColor=white)](https://github.com/wifi75/Aurora/blob/main/docs/linux.es.md)
>
> 🐧 **[Linux (no probada por el autor, sin soporte): AppImage, .deb o compilación con un comando](https://github.com/wifi75/Aurora/blob/main/docs/linux.es.md)**
>
> 🍓 **[Raspberry Pi / ARM de 64 bits: Aurora-Linux-aarch64.AppImage y Aurora-Linux-arm64.deb](https://github.com/wifi75/Aurora/blob/main/docs/raspberry.es.md)** — se recomienda la Raspberry Pi 5 con 4 GB o más; la Pi 4 está al límite; se necesita un sistema de 64 bits. Aún no probada en una Raspberry real.
>
> 🍎 **[macOS (no probada por el autor, sin soporte): Aurora-macOS.dmg para Apple Silicon e Intel](https://github.com/wifi75/Aurora/releases/latest/download/Aurora-macOS.dmg)** — no firmada por Apple: en el primer arranque clic derecho › Abrir (o `xattr -cr /Applications/Aurora.app`). Para el CAT instala Hamlib con `brew install hamlib`. Las actualizaciones se instalan desde la app («Instalar y reiniciar»), como en Windows: deja Aurora en Aplicaciones, no abierta desde el .dmg; en el primer arranque tras una actualización macOS puede volver a pedir confirmación, porque Aurora no está firmada por Apple.

Una estación de radioaficionado multimodo de nuevo concepto (FT8, FT4, JT65, JT9, JT4, Q65, MSK144, FST4, FST4W, WSPR, JTTY, PSK31/PSK63, RTTY, CW, Olivia, Contestia, SSTV y satélites): interfaz de impacto, automatización de los QSO y control remoto desde el teléfono. Tiene un motor propio de decodificación y transmisión; Aurora es cerebro, motor y pantalla.

Diseño y desarrollo: Tiziano Cassone (IU3WJQ)

## Estado

Versión 1.6.16: motor propio multimodo (FT8, FT4, JT65 A/B/C, JT9, JT4 A–G, Q65, MSK144, FST4, FST4W, WSPR y JTTY) con recepción y transmisión, CAT para todas las radios y pantalla de la radio, además de las páginas PSK31/PSK63, RTTY, CW, Olivia, Contestia (y SSB para el log y los concursos en fonía), SSTV y Satélites.

- **1.6.16**: receptor RTL-SDR en BETA (Ajustes › SDR (beta), apagado de fábrica, aún no probado con un dongle real: se buscan probadores); SSTV: nuevo modo MP73; WSPR: país correcto de quien transmite; Cat4OM: VFO B en la pantalla de la radio (#196); teléfono: emparejamiento conservado si el navegador pierde la cookie; elemento de menú elegido y filas coloreadas más legibles; correcciones de errores menores.
- **1.6.15**: nueva opción «Filas compactas» (Ajustes › Apariencia › Lista y unidades, desactivada de fábrica) para listas de mensajes más bajas y sin líneas de separación; cinco páginas nuevas y sencillas en la Guía (primer contacto en FT8, conectar la radio, primera foto SSTV, glosario, ver y oír mejor) y correcciones de la Guía; el texto del comando de macro <TUNE> dice cómo funciona de verdad; correcciones menores.
- **1.6.14**: FT8: el doble clic en una línea DXpedition «A RR73; B <DX> rpt» llama al DX entre < >, como WSJT-X (#193); Actividad de banda conserva el último mensaje de la estación del QSO con «Mensajes del QSO solo en la ventana RX» activado (#193); nueva página de la Guía «Mi primer QSO en CW» y páginas de macros y CW más sencillas; Log: columna País vacía rellenada desde cty.dat; correcciones menores.
- **1.6.13**: Actividad de banda: la estación llamada ya no desaparece de la lista (#193); FT8: los mensajes con /R se descartan fuera de los concursos, como en WSJT-X (#193); texto legible en las filas coloreadas por un programa conectado; SSTV: visor de fotos ordenado, «Nueva / Borrar todo» con confirmación, frecuencia de la banda en uso en lugar de siempre 20 m, FSK ID final conservado en los modos lentos, 17 fotos de ejemplo nuevas; correcciones de errores menores.
- **1.6.12**: Desplazamiento de frecuencia para transverters (ajustes de Radio, desactivado de fábrica); NAVTEX solo en recepción en la página de los modos de texto (#191); FT8: las falsas decodificaciones «CQ INDICATIVO/R LOCALIZADOR» se descartan como en WSJT-X (#193); SSTV, la vista previa de Transmitir se redibuja al volver de Recibir (#189); correcciones de errores menores.
- **1.6.11**: Cascada más ligera en los PC con pocos procesadores: con «PC lento» activado o cuando la cascada se retrasa se calcula de forma más ligera, la decodificación recibe siempre todo el audio (#186); correcciones menores.
- **1.6.10**: SSTV, pestaña Transmitir con la disposición de Recibir: vista previa grande, franja de espectro y cascada debajo, paneles movibles y «Restablecer disposición» (#189); Guía actualizada; correcciones menores.
- **1.6.9**: Satélites: el Doppler ya no mueve la radio con la página cerrada (#190); FM datos automático solo en 144,500 (#188); SSTV, pestaña Transmitir: botón «Tamaño real» (#189); paquete de asistencia con los ajustes de la Secuencia (#182); correcciones menores.
- **1.6.8**: SSTV, pestaña Transmitir: «+ Foto recibida» toma siempre la última imagen llegada; vista previa de la composición más grande en pantalla ancha (#189); correcciones menores.
- **1.6.7**: solo la ventana RX conserva los mensajes del DX a otros, Actividad de banda y teléfono como en la 1.6.5 (#173); reconocidos los mensajes para nosotros con indicativos compuestos; ventana Transmisión: «Contactado/✔» actualizado tras cada QSO, confirmaciones con tarjeta QSL sin Club Log, distintivo LoTW más estable (#187); Guía del Split corregida; sin paquetes «crash» falsos en Windows; correcciones menores.
- **1.6.6**: ventana RX: las líneas de la estación llamada dirigidas a otros ya no desaparecen en nuestra siguiente transmisión (#173); ventana Transmisión: el distintivo «LoTW» del DX sale solo de la lista ARRL y solo para el remitente (#187); «FM datos en las frecuencias FM»: las frecuencias de llamada SSTV 144.500 y 432.500 MHz cuentan como FM (#188); correcciones menores.
- **1.6.5**: opción, apagada de fábrica, para ver en la ventana Transmisión si el DX usa LoTW y si ya está trabajado o confirmado (#187); opción, apagada de fábrica, para seguir llamando en un pile-up solo con el interruptor Tx/Rx Split (#182); sin paquetes «crash» falsos tras una actualización; más ligero en CPU y memoria.
- **1.6.4**: con «Split: Rig», si la radio no acepta el split, Aurora no transmite en ese periodo (aviso «Transmisión cancelada: split no aplicado») y lo intenta de nuevo en el siguiente; con Hamlib también comprueba que la radio esté realmente en split.
- **1.6.3**: clic en las cifras de la frecuencia arriba a la derecha para escribirla, rueda del ratón sobre la cifra (opción apagada de fábrica); opción, apagada de fábrica, que pone la radio en USB datos al pasar a un modo digital, con Hamlib y TCI (#173).
- **1.6.2**: la ventana RX conserva sus líneas (#173); Lorenzo se cierra al quitar la marca y con la X se oculta, reabriéndose enseguida; pastillas «no confirmado = nuevo» en el Filtro de Actividad de banda (#183); Actividad de banda ya no se vacía con split (#185); ficha del indicativo estable y estimación opcional del rumbo desde el centro del país (#184); split y TCI verificados antes de transmitir; Wait and Call sigue armado tras una parada por QRM, «DE <indicativo> 73» inicia la llamada, QRZ dirigido, Tx hasta el 73 opcional en MSK144/Q65. Probado con pruebas automáticas, aún no en el aire.
- **1.6.1**: Lorenzo se abre al marcar la casilla, la Tierra se aleja con la rueda, ventana movible, barra ordenada, radar y panel en el área libre, haz del radar que siempre gira; cascada en modo compatible (sin tarjeta gráfica) cuando WebGPU y WebGL2 no funcionan (#182).
- **1.6.0**: Lorenzo – Ham Radio Alert, ventana de avisos opcional (apagada de fábrica) con Tierra de la NASA, radar del haz y panel de diplomas, listas de deseados e ignorados, reglas por tipo para sonido, voz, popup y teléfono, estados de EE. UU. y provincias canadienses, actividad por banda e índices solares; FM datos escrito automáticamente en las frecuencias FM (opción, #180); los tres botones de CQ del Tx6 se pueden editar; la cascada vuelve a intentarlo sola en lugar de quedarse apagada (#182). Probado con pruebas automáticas, aún no en el aire.
- **1.5.9**: la pestaña Transmitir del SSTV muestra el espectro y la cascada de la señal que sale; vista «Limpia» en directo al recibir y gráfico de sintonía analógico más reactivo; la recepción se cierra al instante al acabar la señal; «Guardar» de la foto limpia corregido; recuadros SSTV en cuadrícula y menú lateral más ancho; modos FM y FM datos escritos en la radio (#180); aviso «ninguna radio conectada» una sola vez (#179); menús de filtros del cluster visibles de nuevo; salida HamDRM 1,5 dB más fuerte. Probado con pruebas automáticas, todavía no en el aire.
- **1.5.8**: autospot POTA opcional para los activadores; en la caza POTA se puede volver a llamar a quien cambió de parque; colores de los indicativos de JTAlert y peticiones UDP más tolerantes. Probado con pruebas automáticas, todavía no en el campo.
- **1.5.7**: recuadro de sintonía para SSTV digital (HamDRM) con espectro, cascada y marcas de los pilotos; menú y contenido SSTV centrados con la ventana ancha; vista «Limpia» corregida; tiras de miniaturas con flechas pequeñas; interruptores activados más visibles; AUTO del nivel de entrada sube también con volumen muy bajo.
- **1.5.6**: página SSTV con un único menú lateral (Transmitir | Recibir, frecuencia en kHz, modo, vista, envío), una sola línea de estado, imagen 4:3, paneles movibles y redimensionables con «Restablecer disposición», escucha siempre activa; dirección CI-V también en hexadecimal (B2, B2h, 0xB2).
- **1.5.5**: compositor SSTV con macros, capas reordenadas arrastrando, capas ocultas e imagen recibida arrastrada; histograma de sintonía SSTV más claro; barra de transmisión SSTV en una línea; SSTV digital (HamDRM) compatible con QSSTV y EasyPal, con indicadores de recepción y opciones avanzadas; modificador del CQ en FT8/FT4 con tres opciones rápidas; «Introducir QSO» de los modos digitales con campos extra, Guardar y Limpiar; «Limpia» en SSTV ya no estropea las imágenes buenas.
- **1.5.1–1.5.4**: QSL Manager en una ventana aparte (segunda pantalla); tarjetas de mensajes con enlace visible y pulsable; SSTV digital solo en las frecuencias IARU R1; al iniciar un cartel para donaciones (como máximo 4 veces, nunca durante TX o QSO, nunca en el teléfono). 1.5.3: mensajes del autor firmados con 20 diseños, icono, más botones y «No mostrar más» (en Aurora y en la bandeja); log SSTV con la frecuencia correcta; actividad de banda WSPR/FST4W con los filtros; modo de la radio desde el spot también con Cat4OM, TCI y OmniRig. 1.5.4: la tarjeta de actualización ya no muestra «la conexión no es privada» en las redes de empresa.
- **Estación**: lista de mensajes como en JTDX (país con bandera, distancia, filas coloreadas por tipo, indicativo llamado y llamadas dirigidas a ti resaltados), cascada WebGPU/WebGL2 con barras Rx/Tx arrastrables, Tx1–Tx6 con la fase del QSO, barra de bandas y modo (FT8/FT4) con cambio desde la página.
- **Cola de llamantes**: clic derecho sobre una estación que llama para ponerla en cola (etiqueta «IN CODA» con su puesto); con el QSO registrado, Aurora responde a la primera; el interruptor «Risp. a tutti» pone en cola automáticamente a quien te llama; «Canc DX» detiene al instante la transmisión. Solo con el motor propio.
- **Modos**: desde el selector FT8, FT4, JT65 (submodos A/B/C con promedio de los periodos, para EME), JT9, JT4 (A–G), Q65, MSK144 (5/10/15/30 s y mensajes «Sh»), FST4 y FST4W (periodos de 15 s a 30 min), WSPR-2 (baliza con porcentaje de Tx), JTTY (teclado a teclado en 4-GFSK a 31,25 baudios, tramas de 1,888 s, con botones Run / S&P / Chat y macros F1-F8; etiquetas de los indicativos en la cascada, un clic fija DX Call y, a elección, la frecuencia Tx; desde WSJT-X 3.3.0), además de las páginas PSK31/PSK63, RTTY, CW, Olivia, Contestia, SSTV, WEFAX (mapas del tiempo, solo recepción) y Satélites (seguimiento, Doppler, rotor); interruptor «JT65+JT9» para decodificarlos juntos (tras cambiar de modo hacen falta uno o dos minutos); Fox/Hound (también UltraFOX) con saltos de frecuencia y «Filtro» (solo decodifica ±60 Hz alrededor de Rx, ±290 Hz en Hound, en FT8); modo SWL como JTDX. Estado y paridad con JTDX en `docs/2026-10-26-jt65-jt9.md` (documentación en italiano).
- **SSB y concursos en fonía**: modo SSB con vista de tres columnas (log, introducción del QSO en una fila, DX Cluster) y concursos en fonía; barra de bandas directas con las frecuencias IARU R1.
- **Macros y rotor**: barra de macros con engranaje, filas Ctrl/Shift y carácter de los botones a elegir; rotor más pequeño y móvil, que se controla con un clic en la rosa de los vientos.
- **Log del contest**: el log del contest muestra el intercambio enviado y recibido (número de serie, estado o sección) en dos columnas elegidas con el lápiz; la guía del primer arranque ya no muestra avisos de la estación mientras se rellena.
- **Paquete de asistencia**: el paquete que Aurora envía a quien la desarrolla lleva ahora los comandos enviados a la radio con las respuestas, los ajustes y el estado de la radio, el PC, el audio, la ventana, los últimos errores de la página y un resumen del registro (siempre sin datos personales); en las Icom sin modo de datos en Hamlib (IC-756PRO) Aurora ya no saca la radio de USB-D.
- **Icom IC-756PRO**: con Hamlib la radio ya no acaba en el VFO B tras reiniciar Aurora (el VFO B ya no se lee si la radio no dice en qué VFO está).
- **QSO y comandos**: el PTT ya no se enciende y apaga al final del QSO cuando el último mensaje del DX se decodifica tarde (la transmisión empezada se deja terminar, como en WSJT-X) y los botones de la ventana Comandos muestran todo el borde inferior.
- **Logger32**: la Guía explica el mapa UDP (puerto 2237), cómo abrirlo y el diagnóstico.
- **RTTY**: opción «Diddle en espera» (activada por defecto): el botón RX/TX de abajo pone en transmisión incluso con la casilla vacía y envía el diddle como MMTTY y fldigi; se desactiva en los ajustes.
- **CW por TCI**: nueva salida CW «TCI (CWX de la radio)», con el comando TCI `cw_macros` (Flex, ExpertSDR).
- **WSPR y FST4W**: baliza con potencia, «Tx Pct» y subida opcional de los spots a WSPRnet, apagada de fábrica. Todo está en Ajustes › Modos › WSPR · FST4W; las opciones de decodificación de WSJT-X están en Ajustes › Modos › FT8 · FT4 › Decodificación (y en las páginas JT65 · JT9 · FST4 y VHF · EME).
- **Controles como JTDX**: AutoSeq, 1 QSO, Risp B4, Bypassa, Salta Tx1, Periodo Tx, AutoTX, Abilita Tx, Tx/Rx Split, frecuencias Tx/Rx con copia, Canc DX; el doble clic en un mensaje fija el DX, elige el mensaje con el que empezar y enciende Abilita Tx, de modo que Aurora lo llama en el periodo justo (opción «Doble clic: responder a la estación» en Ajustes › Modos › FT8 · FT4 › Mensajes y filtros; apagada, el doble clic solo selecciona). AutoTX: al encenderlo se enciende también Abilita Tx, y al terminar un QSO el CQ vuelve a salir solo únicamente si está encendido.
- **Transmisión**: CQ, mensaje libre, frecuencia Tx, nivel Pwr vertical, STOP TX siempre activo (discreto en reposo, completo al transmitir); la tecla Esc hace lo mismo (apaga las Automatizaciones y Abilita Tx; AutoTX y AutoSeq se quedan como están). No tiene opciones: siempre está habilitada (permanecen STOP TX, los topes y las automatizaciones apagadas por defecto).
- **Automatizaciones**: respuestas a los CQ con novedades; arrancan apagadas y en prueba en vacío, con topes, dead-man y STOP.
- **Ajustes por tema**: un árbol con cinco familias (Estación, Modos, «Log, clúster y servicios», Aspecto y avisos, Acceso y asistencia) más la página Información, con páginas como Radio (CAT y PTT), Cascada, Secuencia, Log y servicios y Programas conectados; búsqueda en todos los ajustes, errores junto al campo.
- **Ocho idiomas** (italiano, inglés, alemán, francés, español, portugués, neerlandés, ruso) y un tooltip en cada control.
- **Ayuda y estadísticas**: ayuda breve integrada en siete idiomas; página Estadísticas con diplomas, QSO por banda y países que faltan; tus mensajes transmitidos aparecen como filas `Tx`.
- **DX Cluster, reloj, registro**: ventana DX Cluster (servidores telnet públicos o propios; si están todos caídos, spots de la web desde DX Summit o HamQTH; doble clic = la radio va a la frecuencia del spot; Split DX: con «UP 5», «5UP» o «QSX» en el comentario el doble clic pone la radio en split en el VFO B; columna Modo también para CW y SSB, del band plan IARU Región 1 cuando el comentario no lo dice), cliente NTP con indicador del reloj, ventana Log de Log4OM2 de solo lectura.
- **Herramientas de la estación**: nivel del audio de entrada con control deslizante y AUTO sobre el volumen de grabación de Windows, historial de mensajes recibidos (30 días, con búsqueda), spots del cluster en la cascada, diagnóstico automático (reloj, audio, indicativo), página Propagación con PSK Reporter y hamqsl.com (**encendidos de fábrica, se pueden apagar**) y mapa de los QSO y de las estaciones recibidas.
- **Mapa DX** (al estilo GridTracker): 15 fondos, mapa nocturno automático, línea gris con crepúsculos, Sol y Luna, estaciones en el aire que se desvanecen, líneas en arco animadas, cuadrículas trabajadas y confirmadas por banda y modo, clic con cuadrícula, distancia, país y zonas CQ/UIT; separable.
- **Radio**: pantalla de la radio arriba con la pantalla ampliada (segundo VFO, instrumentos, PRE/ATT, AGC, NB/NR/notch, ganancias, RIT/XIT), cada elemento se activa en Ajustes › Estación › Radio (CAT y PTT); la cascada sigue el ancho del filtro de la radio leído por CAT; un rigctld huérfano se cierra solo; en Windows «Restaurar Hamlib» vuelve a descargar rigctld si el antivirus lo quita.
- **DXpediciones**: calendario NG3K (Servicios en línea, apagado por defecto) junto a los CQ: en el aire, escuchadas ahora, próximas e historial; junto al país la vía QSL (LoTW, OQRS, manager).
- **Ajustes**: árbol de familias y páginas con búsqueda, «?» con la explicación de cada elemento, página Información (versión, autor, licencia, enlaces). Se abren solo en el PC donde corre Aurora (ventana del programa o localhost), no desde un teléfono ni otro dispositivo conectado a la dirección IP.
- **Teléfono**: PWA en la misma red, con la página Estación en pestañas y botones pensados para el dedo (pantallas de hasta 640 px); vinculación con código (duración decidida por ti) o acceso sin código para las pruebas.
- **Logs e integraciones**: envío directo a Wavelog/Cloudlog, ClubLog, QRZ.com y LoTW (TQSL); integraciones UDP con multicast y opciones por programa, XML de N1MM; página de exportación ADIF con «Guardar como».
- **De WSJT-X 3**: decodificación a7/a8 y FT8 multihilo, Wait and Reply/Call, cambio de banda automático, full duplex, verificación del Fox (OTP), bloqueo de la Tx por UDP, parada con ROE alta, mensajes no codificables bloqueados, filtros de WSJT-X 3, Hamlib 4.7.2.
- **OmniRig y Cat4OM**: OmniRig se controla directamente por COM como WSJT-X (sin PowerShell, sin «acceso denegado», PTT más rápido); Cat4OM nativo, Aurora y Log4OM controlan la misma radio a la vez (grupo y puerto encontrados solos desde el puerto de gestión 17300, como Decodium) (Ajustes › Estación › Radio (CAT y PTT)); split Rig/Fake It también con OmniRig y TCI; retardo Tx ajustable (0-0,5 s); si el puerto COM está ocupado, Aurora dice qué programa lo usa.
- **Decodificadores alineados con WSJT-X 3.3**: FT8 (prioridad a la frecuencia Rx, OSD 4 para las respuestas del QSO, a priori para /P e indicativos compuestos), FT4 (búsqueda de candidatos de WSJT-X), Q65 (promedio con la lista del QSO, corrección de la deriva) JT65/JT9 (umbrales de WSJT-X, ventana Rx), MSK144, FST4/FST4W y WSPR.
- **JTTY** (desde WSJT-X 3.3.0): charla de teclado a teclado en 4-GFSK a 31,25 baudios con tramas de 1,888 s, entre los modos digitales, con botones Run / S&P / Chat y macros F1-F8. Los indicativos de los CQ y de los «CALL:» aparecen como etiquetas en la cascada; un clic fija DX Call y, a elección, la frecuencia Tx. Falta probarlo en el aire con WSJT-X 3.3.0; el receptor es simplificado.
- **Alineado con WSJT-X 3.3.0 beta 11**: WSPR (OSD más fiable y una quinta prueba en la recuperación de señales débiles), TCI (gestión del split más robusta) y Q65 EME con Cabrillo desde el log ADIF.
- **«Bandas abiertas»**: PSK Reporter en tiempo real sobre una conexión cifrada (TLS, activada de fábrica, se apaga en Ajustes › Servicios en línea), columna de acimut en cada fila, reconexión automática si el servidor se calla y crédito a PSK Reporter con el enlace a pskreporter.info.
- **Instalador en siete idiomas** (italiano, inglés, alemán, francés, español, portugués, neerlandés); la interfaz está en ocho idiomas: el neerlandés y el ruso son primeras versiones, en revisión.
- **Display y clúster**: displays de radio estilo Yaesu FT-2000 e Icom IC-7610; DXpediciones NG3K resaltadas en el DX Cluster con el color que elijas; vista previa en directo de la cascada en los ajustes; diagnóstico de fallos siempre activo.
- **Contest (beta)**: página dedicada con 23 concursos FT8/FT4 y VHF (reglamentos y fechas de cada año) más uno «Personalizzato» que configuras tú, secuencia de concurso como WSJT-X, duplicados, puntos, multiplicadores y puntuación prevista en directo, categoría y operadores, log con Cabrillo, EDI y ADIF.
- **Concursos en modos de texto (RTTY, PSK, CW)**: 90 concursos que se siguen organizando, cada uno un archivo `.contest` legible con las reglas de su reglamento (`[Score]`, más un `[Script]` aislado para casos especiales) y sus macros; puntuación, duplicados, multiplicadores que faltan y valor de un indicativo mientras se escribe; importar y exportar un concurso (.zip) para compartirlo. Comandos como `<PREVNRS>` y `<QSOBEFORETIME>` salen del log del concurso; Aurora nunca inicia programas externos (`<EXEC:...>` se quita). Copia automática diaria de ajustes, log, macros y concursos en `copie-automatiche` (las últimas 28).
- **UltraFOX**: implementación propia en Rust con el código polar AQP-127 (implementación de Tiziano Cassone IU3WJQ; tablas y algoritmo de Nico Palermo IV3NWV, usados con su permiso), compatible con SuperFox de WSJT-X (transmisión y recepción). Experimental.

Lo que falta: `docs/mancante.md`. Resultados de las pruebas con JTDX: `docs/fase0-rapporto.md` (documentación en italiano).

## Instalación (Windows)

La forma más sencilla: el instalador `Aurora_X.Y.Z_x64-setup.exe` (programa con icono en la bandeja, inicio con Windows y actualizaciones firmadas). Cómo se instala, dónde están los datos y cómo se hace una versión: `docs/installer-windows.md` (documentación en italiano).

**Requisitos** (orientativos, en verificación): Windows 10 u 11 de 64 bits. Mínimo para FT8 y CW de un canal: procesador de 2 núcleos y 4 GB de memoria. Recomendado para BIGScan (decodificación de toda la banda) y CW con el filtro ancho de 1000 Hz en una banda concurrida: 4 núcleos y 8 GB. Medido en un procesador de sobremesa reciente, los receptores CW usan cerca del 2 % de un núcleo y BIGScan con 30 estaciones CW cerca del 14 % (`docs/prestazioni-cw.md`); en los PC lentos o que se calientan, el Ahorro de energía reduce BIGScan solo (Guía, «PC lento o que se calienta»).

## Inicio rápido (Windows)

```
.\scripts\avvia-sviluppo.ps1 -Motore
```

Inicia el core (puerto 8787) y la interfaz (puerto 5173) en una sola pestaña de Windows Terminal; con `-Motore` usa el motor de Aurora en la tarjeta de sonido (`-Audio "USB Audio"` para elegirla). Abre la página **desde la dirección IP del PC** (por ejemplo `http://192.168.1.225:8787`), no desde `localhost`: es la misma dirección que usa el teléfono.

Para tener también la cascada, define `AURORA_AUDIO_DEVICE` (parte del nombre de la entrada de audio, por ejemplo `USB Audio`): sin ella, la cascada queda vacía.

Para servir la interfaz compilada desde el core (sin el servidor de desarrollo): `cd app && npm run build`, y luego inicia Aurora con `AURORA_UI_DIR=app\dist` y `AURORA_BIND=0.0.0.0:8787`.

### Conectar un teléfono

```
.\scripts\associa-telefono.ps1 -Porta 8787
```

Muestra un código de 8 cifras y un QR; el código vale durante el tiempo que decidas en Ajustes › Acceso y asistencia › Smartphone (10 minutos por defecto), es de un solo uso y se bloquea tras cinco intentos fallidos. Sin contraseña: el acceso es por dispositivo vinculado y se revoca desde la lista.

Durante las pruebas se puede activar el **acceso sin código** (Ajustes › Acceso y asistencia › Smartphone, o `AURORA_OPEN_ACCESS=1`): vale solo para quien está en la red doméstica, nunca para internet ni proxies, y se apaga en cualquier momento desde el PC.

### CAT: la radio para todos los modelos

En Ajustes › Estación › Radio (CAT y PTT) se elige cómo controlar la radio (frecuencia, modo, PTT, split): **Hamlib** mediante `rigctld` (más de 300 modelos, la opción por defecto) OmniRig (directamente por COM) o el Cat4OM nativo; también TCI, FT-991 Link y Ham Radio Deluxe (HRD Rig Control). Perfiles con nombre, detección de la radio y estado en tiempo real. Guía del usuario y pruebas con la radio real en `docs/cat-radio.md` (documentación en italiano).

## Configuración

Variables de entorno (lista completa en `.env.example`): `AURORA_BIND`, `AURORA_DATA_DIR`, `AURORA_UI_DIR`, `AURORA_ENGINE` (`native` / `sim`), `AURORA_UDP_LISTEN`, `AURORA_UDP_FORWARD`, `AURORA_AUDIO_DEVICE`, `AURORA_HISTORY_DAYS`, `AURORA_CTY_PATH`, `AURORA_WORKED_ADIF`, `AURORA_RIG` (`none`, `omnirig`, `hamlib`), `AURORA_RIGCTLD`, `AURORA_EXPORT_UDP`, `AURORA_EXPORT_FILE`, `AURORA_TX_POWER`, `AURORA_PAIR_TTL_SECS`, `AURORA_OPEN_ACCESS`, `AURORA_TRUST_LOCAL`, `AURORA_AUTO_*`.
Las preferencias de visualización (colores, filtros, idioma, bandas, macros) se guardan en el navegador; frecuencias, programación, reglas de la automatización, duración del código y radio (`radio.json`: modelo, puerto, perfiles) están en `data/`.

## Estructura

```
core/crates/   aurora-core  udp-bridge  udp-hub  engine-jtdx  engine-sim
               dxcc (cty.dat)  audio-spectrum  logbook  qso-engine  qso-export
               rig-control  auth  remote-api  aurora
app/src/       pages  components  settings  lib  i18n  render  state  api
scripts/       avvia-sviluppo.ps1  associa-telefono.ps1
docs/          especificación, planes, informes, API, mancante.md (en italiano)
```

## Documentación (en italiano)

- Especificación: `docs/2026-10-24-aurora-design.md` · API: `docs/api.md` · Flujos UDP: `docs/udp-flussi.md`
- Planes: `docs/2026-10-24-aurora-piano*.md` · Informes: `docs/fase0-rapporto.md`, `docs/piano2-rapporto.md`, `docs/piano3-rapporto.md`, `docs/piano4-rapporto.md`
- Lo que falta: `docs/mancante.md` · Memoria del proyecto: `memory.md` · Historial: `CHANGELOG.md`

<a id="sviluppo"></a>

## Desarrollo

```
cd core && cargo test --workspace      # 1686 pruebas del core
cd app && npm install && npm test      # 839 pruebas de la interfaz
cd app && npm run build                # compilación de producción (tsc + vite)
cd core && cargo clippy --workspace --all-targets
```

En el PC con Aurora encendida, las pruebas del core se lanzan con `--target-dir target/testrun` (de lo contrario Windows bloquea `aurora.exe`).

## Apoya Aurora

Aurora es gratuito y lo seguirá siendo. Si te resulta útil y quieres ayudar a su desarrollo, puedes donar con PayPal:

[![Donar con PayPal](https://img.shields.io/badge/Donar_con-PayPal-00457C?style=for-the-badge&logo=paypal&logoColor=white)](https://www.paypal.com/donate/?hosted_button_id=MY55Q6GDQEH8L)

Muchas gracias a quienes ya han donado: vuestro apoyo cuenta. Los colaboradores que lo deseen aparecen en [SOSTENITORI.md](SOSTENITORI.md).

## Licencia

Aurora es software libre, publicado con la **GNU General Public License versión 3** (`GPL-3.0-only`: el motor propio contiene algoritmos de JTDX y WSJT-X, publicados con la GPL 3): texto completo en [`LICENSE`](LICENSE). Copyright (C) 2026 Tiziano Cassone (IU3WJQ). Las bibliotecas de terceros y sus avisos están en [`THIRD-PARTY-NOTICES.md`](THIRD-PARTY-NOTICES.md) y [`docs/licenze-terze-parti.md`](docs/licenze-terze-parti.md) (documentación en italiano).

Si usas el código o las tablas de Aurora en un proyecto tuyo, te pido por cortesía que me lo hagas saber abriendo una incidencia en GitHub y que cites al autor, Tiziano Cassone IU3WJQ.

Quien redistribuya Aurora, incluso modificada, debe hacerlo con la misma licencia y poner a disposición los fuentes. Las bibliotecas de terceros que incluye la interfaz (`leaflet` para el mapa, licencia BSD-2-Clause, `world-atlas` y `topojson-client`, licencia ISC; las teselas del fondo del mapa son de Esri y National Geographic, con su atribución en el mapa, y las demás dependencias enumeradas en `app/package.json` y `core/Cargo.toml`) conservan sus propias licencias.

Mapas de la Tierra: NASA Earth Observatory (Blue Marble Next Generation, Black Marble), imágenes de la NASA de uso libre citando la fuente; mapa político dibujado por Aurora con datos de Natural Earth (dominio público). Véase [`docs/mappe.md`](docs/mappe.md) (en italiano).

**Marcas.** Aurora es un proyecto de software libre independiente de Tiziano Cassone IU3WJQ. No está afiliado a FlexRadio Systems, ni aprobado por ella, ni vinculado con ella. FlexRadio™, SmartSDR™ y AURORA™ (el nombre de la serie de transceptores de FlexRadio) son marcas de sus respectivos propietarios y se citan solo para identificar sus productos.
