# Aurora — Multimode Ham Radio Station

[![Download](https://img.shields.io/github/downloads/wifi75/Aurora/total?label=Download&color=2ea44f&logo=github)](https://github.com/wifi75/Aurora/releases)
[![Sem vírus](https://img.shields.io/badge/Sem%20vírus-0%20dete%C3%A7%C3%B5es-2ea44f?logo=virustotal&logoColor=white)](https://www.virustotal.com/gui/file/863f1515768af8a8d025c28edd7cf228e744abaa07862b547093f40dab6a3c17)
![Visite](https://visitor-badge.laobi.icu/badge?page_id=wifi75.Aurora&left_text=Visite&left_color=%23555&right_color=%238e7bff)
[![Doar](https://img.shields.io/badge/Doar-PayPal-00457C?logo=paypal&logoColor=white)](https://www.paypal.com/donate/?hosted_button_id=MY55Q6GDQEH8L)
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

*À Aurora, a minha filha: a luz de onde este programa tira o nome.* ♥

[English](README.md) · [Italiano](README.it.md) · [Deutsch](README.de.md) · [Français](README.fr.md) · [Español](README.es.md) · **Português**

🌐 **[Site](https://aurora.iu3wjq.com/en/)**

📘 **Manual:** [manual PDF (inglês)](https://aurora.iu3wjq.com/manuals/aurora-manual-en.pdf) · [guias online](https://aurora.iu3wjq.com/en/docs/) · dentro do Aurora: menu **Guia** (`#/guida`).

> 🙏 **Um agradecimento especial a ON7KEC (Luc)**: o seu empenho em testar a fundo cada versão, com as suas ideias, ajuda, conselhos e caça aos erros, é uma grande ajuda para levar o Aurora onde está hoje. Veja [SOSTENITORI.md](SOSTENITORI.md).

> ### Baixar o Aurora
> [![Download](https://img.shields.io/badge/Download-Aurora--Setup.exe-1E90FF?logo=windows&logoColor=white)](https://github.com/wifi75/Aurora/releases/latest/download/Aurora-Setup.exe) [![Download](https://img.shields.io/badge/Download-Aurora--Linux--x86__64.AppImage-FCC624?logo=linux&logoColor=black)](https://github.com/wifi75/Aurora/releases/latest/download/Aurora-Linux-x86_64.AppImage) [![Download](https://img.shields.io/badge/Download-Aurora--Linux--amd64.deb-A81D33?logo=debian&logoColor=white)](https://github.com/wifi75/Aurora/releases/latest/download/Aurora-Linux-amd64.deb) [![Download](https://img.shields.io/badge/Download-Aurora--macOS.dmg-000000?logo=apple&logoColor=white)](https://github.com/wifi75/Aurora/releases/latest/download/Aurora-macOS.dmg) [![latest](https://img.shields.io/github/v/release/wifi75/Aurora?label=latest)](https://github.com/wifi75/Aurora/releases/latest)
>
> A versão 0.11.284 foi analisada com o [VirusTotal](https://www.virustotal.com) (cerca de 70 antivírus) e o Windows Defender: nenhum antivírus a deteta ([resultado](https://www.virustotal.com/gui/file/863f1515768af8a8d025c28edd7cf228e744abaa07862b547093f40dab6a3c17)).
>
> **[Instalador para Windows (última versão)](https://github.com/wifi75/Aurora/releases/latest/download/Aurora-Setup.exe)** · [Página da última versão](https://github.com/wifi75/Aurora/releases/latest)
>
> [![Linux](https://img.shields.io/badge/Guia-Linux-E95420?logo=ubuntu&logoColor=white)](https://github.com/wifi75/Aurora/blob/main/docs/linux.pt.md)
>
> 🐧 **[Linux (não testada pelo autor, sem suporte): AppImage, .deb ou compilação com um comando](https://github.com/wifi75/Aurora/blob/main/docs/linux.pt.md)**
>
> 🍓 **[Raspberry Pi / ARM de 64 bits: Aurora-Linux-aarch64.AppImage e Aurora-Linux-arm64.deb](https://github.com/wifi75/Aurora/blob/main/docs/raspberry.pt.md)** — recomenda-se a Raspberry Pi 5 com 4 GB ou mais; a Pi 4 está no limite; é preciso um sistema de 64 bits. Ainda não testada numa Raspberry real.
>
> 🍎 **[macOS (não testada pelo autor, sem suporte): Aurora-macOS.dmg para Apple Silicon e Intel](https://github.com/wifi75/Aurora/releases/latest/download/Aurora-macOS.dmg)** — não assinada pela Apple: no primeiro arranque clique direito › Abrir (ou `xattr -cr /Applications/Aurora.app`). Para o CAT instala o Hamlib com `brew install hamlib`. As atualizações instalam-se a partir da app («Instalar e reiniciar»), como no Windows: mantém a Aurora em Aplicações, não aberta a partir do .dmg; no primeiro arranque depois de uma atualização o macOS pode voltar a pedir confirmação, porque a Aurora não está assinada pela Apple.

Uma estação de radioamador multimodo de nova concepção (FT8, FT4, JT65, JT9, JT4, Q65, MSK144, FST4, FST4W, WSPR, JTTY, PSK31/PSK63, RTTY, CW, Olivia, Contestia, SSTV e satélites): interface de impacto, automação dos QSO e controle remoto pelo telefone. Tem um motor próprio de decodificação e transmissão; o Aurora é cérebro, motor e tela.

Projeto e desenvolvimento: Tiziano Cassone (IU3WJQ)

## Estado

Versão 1.6.16: motor próprio multimodo (FT8, FT4, JT65 A/B/C, JT9, JT4 A–G, Q65, MSK144, FST4, FST4W, WSPR e JTTY) com recepção e transmissão, CAT para todos os rádios e display do rádio, mais as páginas PSK31/PSK63, RTTY, CW, Olivia, Contestia (e SSB para o log e os concursos em fonia), SSTV e Satélites.

- **1.6.16**: recetor RTL-SDR em BETA (Definições › SDR (beta), desligado de fábrica, ainda não experimentado com uma pen verdadeira: procuram-se testadores); SSTV: novo modo MP73; WSPR: país certo de quem transmite; Cat4OM: VFO B no display do rádio (#196); telefone: associação mantida se o browser perder o cookie; item de menu escolhido e linhas coloridas mais legíveis; correções de erros menores.
- **1.6.15**: nova opção «Linhas compactas» (Definições › Aspeto › Lista e unidades, desligada de fábrica) para listas de mensagens mais baixas e sem linhas de separação; cinco páginas novas e simples no Guia (primeiro contacto em FT8, ligar o rádio, primeira imagem SSTV, glossário, ver e ouvir melhor) e correções do Guia; o texto do comando de macro <TUNE> diz como funciona de facto; correções menores.
- **1.6.14**: FT8: o duplo clique numa linha DXpedition «A RR73; B <DX> rpt» chama o DX entre < >, como o WSJT-X (#193); a Atividade de banda mantém a última mensagem da estação do QSO com «Mensagens do QSO só na janela RX» ligado (#193); nova página do Guia «O meu primeiro QSO em CW» e páginas das macros e do CW mais simples; Log: coluna País vazia preenchida a partir do cty.dat; correções menores.
- **1.6.13**: Atividade de banda: a estação chamada já não desaparece da lista (#193); FT8: as mensagens com /R são descartadas fora dos concursos, como no WSJT-X (#193); texto legível nas linhas coloridas por um programa ligado; SSTV: visualizador de fotos arrumado, «Nova / Limpar tudo» com confirmação, frequência da banda em uso em vez de sempre 20 m, FSK ID final guardado nos modos lentos, 17 fotos de exemplo novas; correções de erros menores.
- **1.6.12**: Desvio de frequência para transverters (definições do Rádio, desligado de fábrica); NAVTEX só em receção na página dos modos de texto (#191); FT8: as falsas descodificações «CQ INDICATIVO/R LOCALIZADOR» são descartadas como no WSJT-X (#193); SSTV, a pré-visualização de Transmitir é redesenhada ao voltar de Receber (#189); correções de erros menores.
- **1.6.11**: Cascata mais leve nos PCs com poucos processadores: com «PC lento» ligado ou quando a cascata fica para trás é calculada de forma mais leve, a descodificação recebe sempre todo o áudio (#186); correções menores.
- **1.6.10**: SSTV, separador Transmitir com a disposição de Receber: pré-visualização grande, faixa de espetro e cascata por baixo, painéis móveis e «Repor disposição» (#189); Guia atualizado; correções menores.
- **1.6.9**: Satélites: o Doppler já não move o rádio com a página fechada (#190); FM dados automático só em 144,500 (#188); SSTV, separador Transmitir: botão «Tamanho real» (#189); pacote de assistência com as definições da Sequência (#182); correções menores.
- **1.6.8**: SSTV, separador Transmitir: «+ Foto recebida» usa sempre a última imagem chegada; pré-visualização da composição maior em ecrã largo (#189); correções menores.
- **1.6.7**: só a janela RX mantém as mensagens do DX a outros, Atividade de banda e telemóvel como na 1.6.5 (#173); reconhecidas as mensagens para nós com indicativos compostos; janela Transmissão: «Contactado/✔» atualizado após cada QSO, confirmações com cartão QSL sem Club Log, sinal LoTW mais estável (#187); Guia do Split corrigido; sem pacotes «crash» falsos no Windows; correções menores.
- **1.6.6**: janela RX: as linhas da estação chamada dirigidas a outros já não desaparecem na nossa transmissão seguinte (#173); janela Transmissão: o sinal «LoTW» do DX vem só da lista ARRL e só para o remetente (#187); «FM dados nas frequências FM»: as frequências de chamada SSTV 144.500 e 432.500 MHz contam como FM (#188); correções menores.
- **1.6.5**: opção, desligada de origem, para ver na janela Transmissão se o DX usa LoTW e se já está trabalhado ou confirmado (#187); opção, desligada de origem, para continuar a chamar num pile-up só com o interruptor Tx/Rx Split (#182); sem pacotes «crash» falsos depois de uma atualização; mais leve em CPU e memória.
- **1.6.4**: com «Split: Rig», se o rádio não aceitar o split, o Aurora não transmite nesse período (aviso «Transmissão cancelada: split não aplicado») e tenta de novo no seguinte; com Hamlib verifica também que o rádio está mesmo em split.
- **1.6.3**: clique nos algarismos da frequência no canto superior direito para a escrever, roda do rato sobre o algarismo (opção desligada de origem); opção, desligada de origem, que põe o rádio em USB dados ao passar a um modo digital, com Hamlib e TCI (#173).
- **1.6.2**: a janela RX guarda as linhas (#173); o Lorenzo fecha-se ao desligar a marca e com o X esconde-se, reabrindo logo; pastilhas «não confirmado = novo» no Filtro da Atividade de banda (#183); a Atividade de banda já não se esvazia com split (#185); ficha do indicativo estável e estimativa opcional do azimute a partir do centro do país (#184); split e TCI verificados antes de transmitir; o Wait and Call continua armado após uma paragem por QRM, «DE <indicativo> 73» inicia a chamada, QRZ dirigido, Tx até ao 73 opcional em MSK144/Q65. Testado com testes automáticos, ainda não no ar.
- **1.6.1**: o Lorenzo abre-se ao marcar a caixa, a Terra afasta-se com a roda, janela móvel, barra arrumada, radar e painel na área livre, feixe do radar que gira sempre; cascata em modo compatível (sem placa gráfica) quando WebGPU e WebGL2 não funcionam (#182).
- **1.6.0**: Lorenzo – Ham Radio Alert, janela de avisos opcional (desligada de origem) com Terra da NASA, radar do feixe e painel de diplomas, listas de desejados e ignorados, regras por tipo para som, voz, popup e telefone, estados dos EUA e províncias canadianas, atividade por banda e índices solares; FM dados escrito automaticamente nas frequências FM (opção, #180); os três botões de CQ do Tx6 podem ser editados; a cascata volta a tentar sozinha em vez de ficar desligada (#182). Testado com testes automáticos, ainda não no ar.
- **1.5.9**: o separador Transmitir do SSTV mostra o espetro e a cascata do sinal que sai; vista «Limpa» em direto na receção e gráfico de sintonia analógico mais reativo; a receção fecha logo no fim do sinal; «Guardar» da foto limpa corrigido; quadros SSTV em grelha e menu lateral mais largo; modos FM e FM dados escritos no rádio (#180); aviso «nenhum rádio ligado» uma só vez (#179); menus dos filtros do cluster outra vez visíveis; saída HamDRM 1,5 dB mais forte. Testado com testes automáticos, ainda não no ar.
- **1.5.8**: autospot POTA opcional para os ativadores; na caça POTA pode-se voltar a chamar quem mudou de parque; cores dos indicativos do JTAlert e pedidos UDP mais tolerantes. Testado com testes automáticos, ainda não no terreno.
- **1.5.7**: quadro de sintonia para SSTV digital (HamDRM) com espectro, cascata e marcas dos pilotos; menu e conteúdo SSTV centrados com a janela larga; vista «Limpa» corrigida; faixas de miniaturas com pequenas setas; interruptores ligados mais visíveis; AUTO do nível de entrada sobe também com volume muito baixo.
- **1.5.6**: página SSTV com um único menu lateral (Transmitir | Receber, frequência em kHz, modo, vista, envio), uma só linha de estado, imagem 4:3, painéis móveis e redimensionáveis com «Repor disposição», escuta sempre ativa; endereço CI-V também em hexadecimal (B2, B2h, 0xB2).
- **1.5.5**: compositor SSTV com macros, camadas reordenadas por arrastamento, camadas ocultas e imagem recebida arrastada; histograma de sintonia SSTV mais claro; barra de transmissão SSTV numa linha; SSTV digital (HamDRM) compatível com QSSTV e EasyPal, com indicadores de receção e opções avançadas; modificador do CQ em FT8/FT4 com três escolhas rápidas; «Inserir QSO» dos modos digitais com campos extra, Guardar e Limpar; «Limpa» em SSTV já não estraga as imagens boas.
- **1.5.1–1.5.4**: QSL Manager numa janela à parte (segundo ecrã); cartões das mensagens com ligação visível e clicável; SSTV digital só nas frequências IARU R1; ao arrancar um cartaz para donativos (no máximo 4 vezes, nunca durante TX ou QSO, nunca no telemóvel). 1.5.3: mensagens do autor assinadas com 20 designs, ícone, mais botões e «Não mostrar mais» (no Aurora e na bandeja); log SSTV com a frequência certa; atividade da banda WSPR/FST4W com os filtros; modo do rádio a partir do spot também com Cat4OM, TCI e OmniRig. 1.5.4: o cartão de atualização já não mostra «a ligação não é privada» nas redes de empresa.
- **Estação**: lista de mensagens como no JTDX (país com bandeira, distância, linhas coloridas por tipo, indicativo chamado e chamadas dirigidas a você em destaque), cascata WebGPU/WebGL2 com barras Rx/Tx arrastáveis, Tx1–Tx6 com a fase do QSO, barra de bandas e modo (FT8/FT4) com troca pela própria página.
- **Fila de chamadores**: clique direito em uma estação que chama para colocá-la na fila (etiqueta «IN CODA» com a posição); com o QSO registrado, o Aurora responde à primeira; o interruptor «Risp. a tutti» coloca na fila automaticamente quem chama você; «Canc DX» interrompe a transmissão na hora. Somente com o motor próprio.
- **Modos**: pelo seletor FT8, FT4, JT65 (submodos A/B/C com média dos períodos, para EME), JT9, JT4 (A–G), Q65, MSK144 (5/10/15/30 s e mensagens «Sh»), FST4 e FST4W (períodos de 15 s a 30 min), WSPR-2 (baliza com percentagem de Tx), JTTY (teclado a teclado em 4-GFSK a 31,25 baud, tramas de 1,888 s, com botões Run / S&P / Chat e macros F1-F8; etiquetas dos indicativos na cascata, um clique define o DX Call e, à escolha, a frequência Tx; desde o WSJT-X 3.3.0), além das páginas PSK31/PSK63, RTTY, CW, Olivia, Contestia, SSTV, WEFAX (cartas meteorológicas, só receção) e Satélites (rastreamento, Doppler, rotor); interruptor «JT65+JT9» para decodificá-los juntos (depois de trocar de modo, esperar de um a dois minutos); Fox/Hound (também UltraFOX) com saltos de frequência e «Filtro» (só descodifica ±60 Hz em torno de Rx, ±290 Hz em Hound, em FT8); modo SWL como no JTDX. Estado e paridade com o JTDX em `docs/2026-10-26-jt65-jt9.md` (documentação em italiano).
- **SSB e concursos em fonia**: modo SSB com vista de três colunas (log, inserção do QSO em uma linha, DX Cluster) e concursos em fonia; barra de bandas diretas com as frequências IARU R1.
- **Macros e rotor**: barra de macros com engrenagem, linhas Ctrl/Shift e caractere dos botões à escolha; rotor menor e móvel, controlável com um clique na rosa dos ventos.
- **Log do contest**: o log do contest mostra a troca enviada e recebida (número de série, estado ou secção) em duas colunas escolhidas com o lápis; o assistente do primeiro arranque já não mostra avisos da estação enquanto se preenche.
- **Pacote de assistência**: o pacote que a Aurora envia a quem a desenvolve leva agora os comandos enviados ao rádio com as respostas, as definições e o estado do rádio, o PC, o áudio, a janela, os últimos erros da página e um resumo do registo (sempre sem dados pessoais); nos Icom sem modo de dados no Hamlib (IC-756PRO) a Aurora já não tira o rádio de USB-D.
- **Icom IC-756PRO**: com Hamlib o rádio já não fica no VFO B depois de reiniciar a Aurora (o VFO B já não é lido se o rádio não diz em que VFO está).
- **QSO e comandos**: o PTT já não liga e desliga no fim do QSO quando a última mensagem do DX é descodificada tarde (a transmissão iniciada deixa-se acabar, como no WSJT-X) e os botões da janela Comandos mostram toda a borda inferior.
- **Logger32**: o Guia explica o mapa UDP (porta 2237), como abri-lo e o diagnóstico.
- **RTTY**: opção «Diddle em espera» (ligada por padrão): o botão RX/TX em baixo coloca em transmissão mesmo com a caixa vazia e envia o diddle como MMTTY e fldigi; desliga-se nas configurações.
- **CW por TCI**: nova saída CW «TCI (CWX do rádio)», com o comando TCI `cw_macros` (Flex, ExpertSDR).
- **WSPR e FST4W**: farol com potência, «Tx Pct» e envio opcional dos spots para o WSPRnet, desligado de fábrica. Tudo está em Definições › Modos › WSPR · FST4W; as opções de decodificação do WSJT-X estão em Definições › Modos › FT8 · FT4 › Descodificação (e nas páginas JT65 · JT9 · FST4 e VHF · EME).
- **Comandos como no JTDX**: AutoSeq, 1 QSO, Risp B4, Bypassa, Salta Tx1, Periodo Tx, AutoTX, Abilita Tx, Tx/Rx Split, frequências Tx/Rx com cópia, Canc DX; o clique duplo em uma mensagem define o DX, escolhe a mensagem com que começar e liga Abilita Tx, e assim o Aurora o chama no período certo (opção «Duplo clique: responder à estação» em Definições › Modos › FT8 · FT4 › Mensagens e filtros; desligada, o clique duplo só seleciona). AutoTX: ao ligá-lo liga-se também Abilita Tx, e no fim de um QSO o CQ recomeça sozinho só se ele estiver ligado.
- **Transmissão**: CQ, mensagem livre, frequência Tx, nível Pwr vertical, STOP TX sempre ativo (discreto em repouso, cheio durante a transmissão); a tecla Esc faz o mesmo (desliga as Automações e Abilita Tx; AutoTX e AutoSeq ficam como estão). Não tem opções: está sempre habilitada (permanecem STOP TX, os limites e as automações desligadas por padrão).
- **Automações**: respostas aos CQ com novidades; começam desligadas e em teste a seco, com limites, dead-man e STOP.
- **Definições por tema**: uma árvore com cinco famílias (Estação, Modos, «Log, cluster e serviços», Aspeto e avisos, Acesso e assistência) mais a página Sobre, com páginas como Rádio (CAT e PTT), Cascata, Sequência, Log e serviços e Programas ligados; pesquisa em todas as definições, erros junto ao campo.
- **Oito idiomas** (italiano, inglês, alemão, francês, espanhol, português, neerlandês, russo) e uma dica em cada controle.
- **Ajuda e estatísticas**: ajuda breve integrada em sete idiomas; página Estatísticas com prêmios, QSO por banda e países que faltam; suas mensagens transmitidas aparecem como linhas `Tx`.
- **DX Cluster, relógio, log**: janela DX Cluster (servidores telnet públicos ou próprios; se estiverem todos em baixo, spots da web do DX Summit ou HamQTH; clique duplo = o rádio vai para a frequência do spot; Split DX: com «UP 5», «5UP» ou «QSX» no comentário o clique duplo coloca o rádio em split no VFO B; coluna Modo também para CW e SSB, do band plan IARU Região 1 quando o comentário não o diz), cliente NTP com indicador do relógio, janela Log do Log4OM2 somente leitura.
- **Ferramentas da estação**: nível do áudio de entrada com cursor e AUTO sobre o volume de gravação do Windows, histórico das mensagens recebidas (30 dias, com busca), spots do cluster na cascata, diagnóstico automático (relógio, áudio, indicativo), página Propagação com PSK Reporter e hamqsl.com (**ligados de fábrica, podem ser desligados**) e mapa dos QSO e das estações recebidas.
- **Mapa DX** (ao estilo GridTracker): 15 fundos, mapa noturno automático, linha cinzenta com crepúsculos, Sol e Lua, estações no ar que desvanecem, linhas em arco animadas, quadrados trabalhados e confirmados por banda e modo, clique com quadrado, distância, país e zonas CQ/UIT; destacável.
- **Rádio**: display do rádio no alto com o display estendido (segundo VFO, instrumentos, PRE/ATT, AGC, NB/NR/notch, ganhos, RIT/XIT), cada item pode ser ligado em Definições › Estação › Rádio (CAT e PTT); a cascata acompanha a largura do filtro do rádio lida via CAT; um rigctld órfão se fecha sozinho; no Windows «Restaurar o Hamlib» baixa de novo o rigctld se o antivírus o remover.
- **DXpedições**: calendário NG3K (Serviços online, desligado por padrão) ao lado dos CQ: no ar, ouvidas agora, próximas e histórico; ao lado do país a via QSL (LoTW, OQRS, manager).
- **Definições**: árvore de famílias e páginas com busca, «?» com a explicação de cada item, página Sobre (versão, autor, licença, links). Abrem-se só no PC onde corre o Aurora (janela do programa ou localhost), não a partir de um telemóvel ou de outro dispositivo ligado ao endereço IP.
- **Telefone**: PWA na mesma rede, com a página Estação em abas e botões pensados para o dedo (telas de até 640 px); associação com código (duração decidida por você) ou acesso sem código para os testes.
- **Logs e integrações**: envio direto para Wavelog/Cloudlog, ClubLog, QRZ.com e LoTW (TQSL); integrações UDP com multicast e opções por programa, XML do N1MM; página de exportação ADIF com «Guardar como».
- **Do WSJT-X 3**: descodificação a7/a8 e FT8 multithread, Wait and Reply/Call, mudança de banda automática, full duplex, verificação do Fox (OTP), bloqueio da Tx por UDP, paragem com ROE alta, mensagens não codificáveis bloqueadas, filtros do WSJT-X 3, Hamlib 4.7.2.
- **OmniRig e Cat4OM**: o OmniRig é comandado diretamente por COM como o WSJT-X (sem PowerShell, sem «acesso negado», PTT mais rápido); Cat4OM nativo, o Aurora e o Log4OM comandam o mesmo rádio ao mesmo tempo (grupo e porta encontrados sozinhos a partir da porta de gestão 17300, como o Decodium) (Definições › Estação › Rádio (CAT e PTT)); split Rig/Fake It também com OmniRig e TCI; atraso Tx ajustável (0-0,5 s); se a porta COM estiver ocupada, o Aurora diz qual programa a está usando.
- **Descodificadores alinhados com o WSJT-X 3.3**: FT8 (prioridade à frequência Rx, OSD 4 para as respostas do QSO, a priori para /P e indicativos compostos), FT4 (pesquisa de candidatos do WSJT-X), Q65 (média com a lista do QSO, correção da deriva) JT65/JT9 (limiares do WSJT-X, janela Rx), MSK144, FST4/FST4W e WSPR.
- **JTTY** (desde o WSJT-X 3.3.0): conversa de teclado a teclado em 4-GFSK a 31,25 baud com tramas de 1,888 s, entre os modos digitais, com botões Run / S&P / Chat e macros F1-F8. Os indicativos dos CQ e dos «CALL:» aparecem como etiquetas na cascata; um clique define o DX Call e, à escolha, a frequência Tx. Falta testar no ar com o WSJT-X 3.3.0; o receptor é simplificado.
- **Alinhado com o WSJT-X 3.3.0 beta 11**: WSPR (OSD mais fiável e uma quinta tentativa na recuperação de sinais fracos), TCI (gestão do split mais robusta) e Q65 EME com Cabrillo a partir do log ADIF.
- **«Bandas abertas»**: PSK Reporter em tempo real sobre uma ligação cifrada (TLS, ligada de fábrica, desliga-se em Definições › Serviços online), coluna de azimute em cada linha, religação automática se o servidor se calar e crédito ao PSK Reporter com a ligação para pskreporter.info.
- **Instalador em sete idiomas** (italiano, inglês, alemão, francês, espanhol, português, holandês); a interface está em oito idiomas: o holandês e o russo são primeiras versões, em revisão.
- **Visor e cluster**: visores de rádio estilo Yaesu FT-2000 e Icom IC-7610; DXpedições NG3K realçadas no DX Cluster com a cor que escolheres; pré-visualização ao vivo da cascata nas definições; diagnóstico de falhas sempre ativo.
- **Contest (beta)**: página dedicada com 23 concursos FT8/FT4 e VHF (regulamentos e datas de cada ano) mais um «Personalizzato» que configuras tu, sequência de concurso como o WSJT-X, duplicados, pontos, multiplicadores e pontuação prevista em direto, categoria e operadores, log com Cabrillo, EDI e ADIF.
- **Concursos em modos de texto (RTTY, PSK, CW)**: 90 concursos ainda organizados, cada um num ficheiro `.contest` legível com as regras do seu regulamento (`[Score]`, mais um `[Script]` isolado para casos especiais) e as suas macros; pontuação, duplicados, multiplicadores em falta e valor de um indicativo enquanto se escreve; importar e exportar um concurso (.zip) para o partilhar. Comandos como `<PREVNRS>` e `<QSOBEFORETIME>` vêm do log do concurso; o Aurora nunca inicia programas externos (`<EXEC:...>` é retirado). Cópia automática diária de definições, log, macros e concursos em `copie-automatiche` (as últimas 28).
- **UltraFOX**: implementação própria em Rust com o código polar AQP-127 (implementação de Tiziano Cassone IU3WJQ; tabelas e algoritmo de Nico Palermo IV3NWV, usados com a sua permissão), compatível com o SuperFox do WSJT-X (transmissão e receção). Experimental.

O que falta: `docs/mancante.md`. Resultados dos testes com o JTDX: `docs/fase0-rapporto.md` (documentação em italiano).

## Instalação (Windows)

O modo mais simples: o instalador `Aurora_X.Y.Z_x64-setup.exe` (programa com ícone na bandeja, início com o Windows e atualizações assinadas). Como instalar, onde ficam os dados e como fazer uma versão: `docs/installer-windows.md` (documentação em italiano).

**Requisitos** (indicativos, em verificação): Windows 10 ou 11 de 64 bits. Mínimo para FT8 e CW de um canal: processador de 2 núcleos e 4 GB de memória. Recomendado para o BIGScan (descodificação de toda a banda) e CW com o filtro largo de 1000 Hz numa banda cheia: 4 núcleos e 8 GB. Medido num processador de secretária recente, os recetores CW usam cerca de 2 % de um núcleo e o BIGScan com 30 estações CW cerca de 14 % (`docs/prestazioni-cw.md`); nos PCs lentos ou que aquecem, a Poupança de energia reduz o BIGScan sozinha (Guia, «PC lento ou que aquece»).

## Início rápido (Windows)

```
.\scripts\avvia-sviluppo.ps1 -Motore
```

Inicia o core (porta 8787) e a interface (porta 5173) em uma única aba do Windows Terminal; com `-Motore` usa o motor do Aurora na placa de som (`-Audio "USB Audio"` para a escolher). Abra a página **pelo endereço IP do PC** (por exemplo `http://192.168.1.225:8787`), não por `localhost`: é o mesmo endereço que o telefone usa.

Para ter também a cascata, defina `AURORA_AUDIO_DEVICE` (parte do nome da entrada de áudio, por exemplo `USB Audio`): sem ela, a cascata fica vazia.

Para servir a interface compilada a partir do core (sem o servidor de desenvolvimento): `cd app && npm run build`, depois inicie o Aurora com `AURORA_UI_DIR=app\dist` e `AURORA_BIND=0.0.0.0:8787`.

### Conectar um telefone

```
.\scripts\associa-telefono.ps1 -Porta 8787
```

Mostra um código de 8 dígitos e um QR; o código vale pelo tempo que você decidir em Definições › Acesso e assistência › Smartphone (10 minutos por padrão), é de uso único e é bloqueado após cinco tentativas erradas. Sem senha: o acesso é por dispositivo associado e se revoga pela lista.

Durante os testes é possível ligar o **acesso sem código** (Definições › Acesso e assistência › Smartphone, ou `AURORA_OPEN_ACCESS=1`): vale somente para quem está na rede doméstica, nunca para a internet ou proxies, e pode ser desligado a qualquer momento pelo PC.

### CAT: o rádio para todos os modelos

Em Definições › Estação › Rádio (CAT e PTT) escolhe-se como comandar o rádio (frequência, modo, PTT, split): **Hamlib** por meio do `rigctld` (mais de 300 modelos, a escolha padrão) OmniRig (diretamente por COM) ou o Cat4OM nativo; também TCI, FT-991 Link e Ham Radio Deluxe (HRD Rig Control). Perfis com nome, detecção do rádio e estado em tempo real. Guia do usuário e testes com o rádio real em `docs/cat-radio.md` (documentação em italiano).

## Configuração

Variáveis de ambiente (lista completa em `.env.example`): `AURORA_BIND`, `AURORA_DATA_DIR`, `AURORA_UI_DIR`, `AURORA_ENGINE` (`native` / `sim`), `AURORA_UDP_LISTEN`, `AURORA_UDP_FORWARD`, `AURORA_AUDIO_DEVICE`, `AURORA_HISTORY_DAYS`, `AURORA_CTY_PATH`, `AURORA_WORKED_ADIF`, `AURORA_RIG` (`none`, `omnirig`, `hamlib`), `AURORA_RIGCTLD`, `AURORA_EXPORT_UDP`, `AURORA_EXPORT_FILE`, `AURORA_TX_POWER`, `AURORA_PAIR_TTL_SECS`, `AURORA_OPEN_ACCESS`, `AURORA_TRUST_LOCAL`, `AURORA_AUTO_*`.
As preferências de visualização (cores, filtros, idioma, bandas, macros) ficam no navegador; frequências, programação, regras da automação, duração do código e rádio (`radio.json`: modelo, porta, perfis) ficam em `data/`.

## Estrutura

```
core/crates/   aurora-core  udp-bridge  udp-hub  engine-jtdx  engine-sim
               dxcc (cty.dat)  audio-spectrum  logbook  qso-engine  qso-export
               rig-control  auth  remote-api  aurora
app/src/       pages  components  settings  lib  i18n  render  state  api
scripts/       avvia-sviluppo.ps1  associa-telefono.ps1
docs/          especificação, planos, relatórios, API, mancante.md (em italiano)
```

## Documentação (em italiano)

- Especificação: `docs/2026-10-24-aurora-design.md` · API: `docs/api.md` · Fluxos UDP: `docs/udp-flussi.md`
- Planos: `docs/2026-10-24-aurora-piano*.md` · Relatórios: `docs/fase0-rapporto.md`, `docs/piano2-rapporto.md`, `docs/piano3-rapporto.md`, `docs/piano4-rapporto.md`
- O que falta: `docs/mancante.md` · Memória do projeto: `memory.md` · Histórico: `CHANGELOG.md`

<a id="sviluppo"></a>

## Desenvolvimento

```
cd core && cargo test --workspace      # 1686 testes do core
cd app && npm install && npm test      # 839 testes da interface
cd app && npm run build                # build de produção (tsc + vite)
cd core && cargo clippy --workspace --all-targets
```

No PC com o Aurora ligado, os testes do core se executam com `--target-dir target/testrun` (caso contrário o Windows bloqueia o `aurora.exe`).

## Apoie o Aurora

O Aurora é gratuito e vai continuar a sê-lo. Se lhe é útil e quer ajudar o seu desenvolvimento, pode doar com o PayPal:

[![Doar com PayPal](https://img.shields.io/badge/Doar_com-PayPal-00457C?style=for-the-badge&logo=paypal&logoColor=white)](https://www.paypal.com/donate/?hosted_button_id=MY55Q6GDQEH8L)

Um grande obrigado a quem já doou: o vosso apoio conta. Os apoiantes que o desejem são agradecidos em [SOSTENITORI.md](SOSTENITORI.md).

## Licença

O Aurora é software livre, publicado com a **GNU General Public License versão 3** (`GPL-3.0-only`: o motor próprio contém algoritmos do JTDX e do WSJT-X, publicados com a GPL 3): texto completo em [`LICENSE`](LICENSE). Copyright (C) 2026 Tiziano Cassone (IU3WJQ). As bibliotecas de terceiros e seus avisos estão em [`THIRD-PARTY-NOTICES.md`](THIRD-PARTY-NOTICES.md) e [`docs/licenze-terze-parti.md`](docs/licenze-terze-parti.md) (documentação em italiano).

Se usares o código ou as tabelas do Aurora num projeto teu, peço-te por cortesia que me avises abrindo uma questão no GitHub e que cites o autor, Tiziano Cassone IU3WJQ.

Quem redistribuir o Aurora, mesmo modificado, deve fazê-lo com a mesma licença e disponibilizar os fontes. As bibliotecas de terceiros incluídas na interface (`leaflet` para o mapa, licença BSD-2-Clause, `world-atlas` e `topojson-client`, licença ISC; os blocos do fundo do mapa são da Esri e da National Geographic, com sua atribuição no mapa, e as demais dependências listadas em `app/package.json` e `core/Cargo.toml`) mantêm as próprias licenças.

Mapas da Terra: NASA Earth Observatory (Blue Marble Next Generation, Black Marble), imagens da NASA de uso livre com citação da fonte; mapa político desenhado pela Aurora com dados de Natural Earth (domínio público). Ver [`docs/mappe.md`](docs/mappe.md) (em italiano).

**Marcas.** A Aurora é um projeto de software livre independente de Tiziano Cassone IU3WJQ. Não é afiliada à FlexRadio Systems, nem aprovada por ela, nem ligada a ela. FlexRadio™, SmartSDR™ e AURORA™ (o nome da série de transceptores da FlexRadio) são marcas dos respetivos proprietários e são citadas apenas para identificar os seus produtos.
