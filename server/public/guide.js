// Tab „Anleitung“: Installation und Bedienung für Laien, Deutsch und Englisch.
// Bilder liegen unter /guide/<de|en>/ (erzeugt mit tools/guide-media/capture.py).
// Die Download-Knöpfe holen die neueste Version von GitHub; solange es kein öffentliches Release gibt,
// erscheint der Hinweis „bald verfügbar“ mit Link auf die Release-Seite.
(() => {
  const REPO = 'AndyQus/qubic-at-home';
  const RELEASES = `https://github.com/${REPO}/releases/latest`;
  const HANDBOOK = { de: `https://github.com/${REPO}/blob/main/docs/USER-GUIDE.de.md`, en: `https://github.com/${REPO}/blob/main/docs/USER-GUIDE.md` };

  // Bilder der Einrichtung (1- bis 4-) sind kleine Dialoge: schmaler zeigen
  const img = (lang, name, alt, cap) => `<figure class="g-fig${/^[1-4]-/.test(name) ? ' g-small' : ''}"><a href="/guide/${lang}/${name}" target="_blank" rel="noopener">`
    + `<img src="/guide/${lang}/${name}" alt="${alt}" loading="lazy"></a>${cap ? `<figcaption>${cap}</figcaption>` : ''}</figure>`;
  const sec = (id, n, title, body) => `<section class="g-sec" id="g-${id}"><h2><span class="g-n">${n}</span>${title}</h2>${body}</section>`;
  const row = (text, media) => `<div class="g-row"><div class="g-text">${text}</div><div class="g-media">${media}</div></div>`;

  // Schematische Darstellung der SmartScreen-Warnung (kein Bildschirmfoto)
  const smartscreen = (t) => `<div class="g-ss-wrap" aria-hidden="true">
    <div class="g-ss"><div class="g-ss-title">${t.ss_title}</div><p>${t.ss_text}</p><p><span class="g-ss-link g-hl">${t.ss_more}</span></p>
      <div class="g-ss-btns"><span class="g-ss-btn">${t.ss_dont}</span></div><div class="g-ss-step">1</div></div>
    <div class="g-ss"><div class="g-ss-title">${t.ss_title}</div><p>${t.ss_text}</p><p class="g-ss-meta">${t.ss_app}: Qubic@home_…_x64-setup.exe<br>${t.ss_pub}: ${t.ss_unknown}</p>
      <div class="g-ss-btns"><span class="g-ss-btn g-hl">${t.ss_run}</span><span class="g-ss-btn">${t.ss_dont}</span></div><div class="g-ss-step">2</div></div>
  </div><p class="muted g-cap">${t.ss_caption}</p>`;

  const T = {
    de: {
      toc: 'Inhalt',
      ss_title: 'Der Computer wurde durch Windows geschützt',
      ss_text: 'Von Microsoft Defender SmartScreen wurde der Start einer unbekannten App verhindert. Die Ausführung dieser App stellt ein potenzielles Risiko für den PC dar.',
      ss_more: 'Weitere Informationen', ss_run: 'Trotzdem ausführen', ss_dont: 'Nicht ausführen',
      ss_app: 'App', ss_pub: 'Herausgeber', ss_unknown: 'Unbekannter Herausgeber',
      ss_caption: 'Schematische Darstellung: erst auf „Weitere Informationen“ (1), dann auf „Trotzdem ausführen“ (2).',
      dl_win: 'Für Windows herunterladen', dl_win_sub: 'Windows 10 und 11, 64 Bit',
      dl_deb: 'Linux: .deb', dl_deb_sub: 'Ubuntu, Debian, Linux Mint',
      dl_appimage: 'Linux: .AppImage', dl_appimage_sub: 'alle anderen Linux-Systeme',
      dl_version: 'Version', dl_loading: 'Suche die neueste Version …',
      dl_soon: '<strong>Der Download ist bald verfügbar.</strong> Sobald die erste Version veröffentlicht ist, erscheinen hier die Knöpfe. Bis dahin findest du den Stand auf der',
      dl_soon_link: 'Download-Seite bei GitHub',
      dl_all: 'Alle Dateien und frühere Versionen',
    },
    en: {
      toc: 'Contents',
      ss_title: 'Windows protected your PC',
      ss_text: 'Microsoft Defender SmartScreen prevented an unrecognized app from starting. Running this app might put your PC at risk.',
      ss_more: 'More info', ss_run: 'Run anyway', ss_dont: "Don't run",
      ss_app: 'App', ss_pub: 'Publisher', ss_unknown: 'Unknown publisher',
      ss_caption: 'Schematic illustration: first click “More info” (1), then “Run anyway” (2).',
      dl_win: 'Download for Windows', dl_win_sub: 'Windows 10 and 11, 64-bit',
      dl_deb: 'Linux: .deb', dl_deb_sub: 'Ubuntu, Debian, Linux Mint',
      dl_appimage: 'Linux: .AppImage', dl_appimage_sub: 'all other Linux systems',
      dl_version: 'Version', dl_loading: 'Looking for the latest version …',
      dl_soon: '<strong>The download will be available soon.</strong> As soon as the first version is published, the buttons appear here. Until then, see the',
      dl_soon_link: 'download page on GitHub',
      dl_all: 'All files and earlier versions',
    },
  };

  const SECTIONS = {
    de: [
      ['about', 'Was ist das?'], ['download', 'Herunterladen'], ['windows', 'Windows installieren'], ['linux', 'Linux installieren'],
      ['setup', 'Erster Start'], ['home', 'Was du siehst'], ['when', 'Wie viel und wann'], ['who', 'Für wen'],
      ['more', 'Weitere Rechner'], ['faq', 'Häufige Fragen'], ['remove', 'Deinstallieren'],
    ],
    en: [
      ['about', 'What is it?'], ['download', 'Download'], ['windows', 'Install on Windows'], ['linux', 'Install on Linux'],
      ['setup', 'First start'], ['home', 'What you see'], ['when', 'How much and when'], ['who', 'Recipients'],
      ['more', 'More computers'], ['faq', 'FAQ'], ['remove', 'Uninstall'],
    ],
  };

  function content(lang) {
    const t = T[lang];
    const L = lang;
    const s = Object.fromEntries(SECTIONS[lang].map(([id, title], i) => [id, { n: i + 1, title }]));
    const S = (id, body) => sec(id, s[id].n, s[id].title, body);
    const toc = `<nav class="g-toc" aria-label="${t.toc}">${SECTIONS[lang].map(([id, title], i) => `<button type="button" data-goto="g-${id}"><span class="g-n">${i + 1}</span>${title}</button>`).join('')}</nav>`;

    if (lang === 'de') return toc
      + S('about', `
        <p class="g-lead">Mit Qubic@home rechnet dein Computer in seiner freien Zeit an Aigarth mit, der offenen KI des Qubic-Netzwerks. Du installierst ein Programm, wählst, für wen du rechnest, und klickst auf <b>Mitmachen</b>. Mehr ist nicht nötig.</p>
        <div class="g-cols">
          <div class="card"><h3>Das brauchst du</h3><ul class="g-list">
            <li>Einen PC mit <b>Windows 10 oder 11</b> (64 Bit) oder <b>Linux</b> (z. B. Ubuntu)</li>
            <li>Einen Prozessor mit <b>AVX2</b>. Das haben fast alle Computer ab etwa 2015. Das Programm prüft es beim ersten Start selbst.</li>
            <li>Eine Internetverbindung</li>
            <li><i>Freiwillig:</i> eine eigene <b>Qubic-Adresse</b> (öffentliche ID, 60 Großbuchstaben), wenn die Belohnung an dich gehen soll. Ohne Adresse rechnest du für ein Projekt.</li>
          </ul></div>
          <div class="card"><h3>Gut zu wissen</h3><ul class="g-list">
            <li>Qubic@home ist kostenlos und werbefrei.</li>
            <li>Kein Konto, keine Registrierung.</li>
            <li>Verdienen wirst du damit wenig, oft weniger, als der Strom kostet. Man macht mit, um die Sache zu unterstützen, wie damals bei SETI@home.</li>
          </ul></div>
        </div>
        <p class="g-warn"><b>Gib niemals deinen Seed ein</b>, weder in der App noch auf einer Webseite. Qubic@home fragt nie danach. Wer danach fragt, ist ein Betrüger.</p>`)
      + S('download', `
        <p>Lade die Datei für dein System herunter. Sie kommt direkt von GitHub, wo auch der Quellcode des Programms liegt. Hast du Windows (Startmenü mit dem Windows-Logo), nimm den ersten Knopf.</p>
        <div id="g-dl" class="g-dl"><p class="muted">${t.dl_loading}</p></div>`)
      + S('windows', `
        <ol class="g-steps">
          <li><h3>Datei herunterladen</h3>
            <p>Klicke oben auf <b>Für Windows herunterladen</b>. Der Browser speichert die Datei <code>Qubic@home_…_x64-setup.exe</code> im Ordner <i>Downloads</i>.</p>
            <p class="g-note">Meldet der Browser, die Datei werde „nicht häufig heruntergeladen“? Das ist bei neuen Programmen normal. Wähle <b>Beibehalten</b> bzw. <b>Behalten</b>. In Microsoft Edge findest du das über die drei Punkte <b>…</b> neben der Meldung.</p></li>
          <li><h3>Datei öffnen</h3>
            <p>Öffne den Ordner <i>Downloads</i> und klicke doppelt auf die Datei. Oder klicke im Browser in der Download-Liste auf <b>Datei öffnen</b>.</p></li>
          <li><h3>Blaues Fenster „Der Computer wurde durch Windows geschützt“</h3>
            <p>Das zeigt Windows bei Programmen, die (noch) kein kostenpflichtiges Herausgeber-Zertifikat haben. Klicke auf <b>Weitere Informationen</b> und dann auf <b>Trotzdem ausführen</b>.</p>
            ${smartscreen(t)}
            <p class="g-note">Öffne nur Dateien, die du über diese Seite heruntergeladen hast.</p></li>
          <li><h3>Installieren</h3>
            <p>Das Installationsprogramm öffnet sich. Klicke auf <b>Weiter</b> und beim Zielverzeichnis noch einmal auf <b>Weiter</b>: Damit beginnt die Installation. Ist sie vollständig, wieder <b>Weiter</b> und zum Schluss <b>Fertigstellen</b>. Lass dabei den Haken bei <i>Qubic@home ausführen</i> gesetzt.</p>
            <p>Du brauchst keine Administratorrechte: Qubic@home wird nur für dein Benutzerkonto installiert.</p></li>
          <li><h3>Fertig</h3>
            <p>Qubic@home startet und führt dich durch die Einrichtung (siehe <a href="#" data-goto="g-setup">Erster Start</a>). Später findest du es im <b>Startmenü</b> und als kleines Symbol <b>neben der Uhr</b> unten rechts (eventuell hinter dem Pfeil <b>^</b>).</p></li>
        </ol>
        <details class="g-faq"><summary>Mein Virenscanner meldet etwas</summary>
          <p>Manche Virenscanner stufen Mining-Programme grundsätzlich als „potenziell unerwünscht“ ein, auch das offizielle Programm von qubic.li, das Qubic@home für dich herunterlädt. Qubic@home prüft vor jedem Start die digitale Signatur und die Prüfsumme dieses Programms, damit niemand ein fremdes Programm unterschieben kann.</p>
          <p>Blockiert <i>Windows-Sicherheit</i> den Miner: Öffne <i>Windows-Sicherheit › Viren- &amp; Bedrohungsschutz › Schutzverlauf</i>, klicke auf den Eintrag und wähle unter <i>Aktionen</i> <b>Zulassen</b> bzw. <b>Auf Gerät zulassen</b>. Mach das nur, wenn du Qubic@home von dieser Seite hast.</p></details>`)
      + S('linux', `
        <div class="g-cols">
          <div class="card"><h3>Ubuntu, Debian, Linux Mint: .deb</h3><ol class="g-list">
            <li>Lade oben die Datei <b>Linux: .deb</b> herunter.</li>
            <li>Öffne ein Terminal (<kbd>Strg</kbd>+<kbd>Alt</kbd>+<kbd>T</kbd>) und gib ein:
              <pre>cd ~/Downloads
sudo apt install ./Qubic*_amd64.deb</pre>
              Dein Passwort wird beim Tippen nicht angezeigt. Das ist normal, einfach tippen und <kbd>Enter</kbd> drücken.</li>
            <li>Starte <b>Qubic@home</b> aus dem Anwendungsmenü.</li>
          </ol></div>
          <div class="card"><h3>Alle anderen: .AppImage</h3><ol class="g-list">
            <li>Lade oben die Datei <b>Linux: .AppImage</b> herunter.</li>
            <li>Rechtsklick auf die Datei › <i>Eigenschaften</i> › <b>Als Programm ausführen</b> erlauben. Oder im Terminal:
              <pre>chmod +x ~/Downloads/Qubic*.AppImage</pre></li>
            <li>Doppelklick auf die Datei startet Qubic@home.</li>
          </ol>
          <p class="muted small">Startet nichts? Auf neueren Ubuntu-Versionen fehlt oft <code>libfuse2</code>: <code>sudo apt install libfuse2t64</code> (Ubuntu 24.04 und neuer) bzw. <code>sudo apt install libfuse2</code> (ältere).</p></div>
        </div>`)
      + S('setup', `
        ${row(`<p>Beim ersten Start führt dich Qubic@home in vier kurzen Schritten durch die Einrichtung. Die Animation zeigt den ganzen Ablauf, hier mit der Wahl <i>Für ein Projekt</i>.</p>`,
          img(L, 'setup.gif', 'Animation: Einrichtung beim ersten Start', 'Der ganze Ablauf in 20 Sekunden'))}
        <ol class="g-steps">
          <li>${row(`<h3>Willkommen</h3><p>Wähle deine Sprache und klicke auf <b>Weiter</b>.</p>`, img(L, '1-welcome.png', 'Willkommen bei Qubic@home'))}</li>
          <li>${row(`<h3>Kann dein PC mitmachen?</h3><p>Das Programm prüft deinen Computer. Steht dort <b>„Ja, dein PC kann mitmachen“</b>, klicke auf <b>Weiter</b>.</p>
            <p class="muted small">Steht dort, dass dein Prozessor nicht passt, kannst du die Einrichtung trotzdem abschließen und von diesem PC aus andere Rechner steuern.</p>`, img(L, '2-check.png', 'Prüfung des Computers'))}</li>
          <li>${row(`<h3>Für wen möchtest du rechnen?</h3><p>Setze einen oder beide Haken:</p><ul class="g-list">
            <li><b>Für mich:</b> Füge deine Qubic-Adresse ein (öffentliche ID aus deiner Wallet, 60 Großbuchstaben). Dorthin geht deine Belohnung.</li>
            <li><b>Für ein Projekt:</b> Wähle ein Projekt aus der Liste. Dafür brauchst du keine eigene Adresse.</li>
            <li><b>Beides:</b> Die Kerne werden halb und halb geteilt. Das kannst du später ändern.</li>
            <li><b>Den Entwickler AndyQus unterstützen:</b> Ab 6 freigegebenen Kernen rechnet 1 Kern für den Entwickler von Qubic@home. Nimm den Haken heraus, wenn du das nicht möchtest.</li></ul>
            <p>Dann klicke auf <b>Mitmachen</b>.</p>
            <p class="g-warn small">Nur die öffentliche ID, <b>nie den Seed</b>.</p>`, img(L, '3-who.png', 'Für wen möchtest du rechnen?'))}</li>
          <li>${row(`<h3>Fertig!</h3><p>Klicke auf <b>OK</b>. Qubic@home rechnet ab jetzt und startet künftig mit dem Computer. Ab Werk rechnet es immer, mit der Hälfte der Prozessorkerne.</p>`, img(L, '4-done.png', 'Fertig'))}</li>
        </ol>`)
      + S('home', row(`
        <p>Die Startseite zeigt, was dein PC gerade tut:</p><ul class="g-list">
          <li><b>Rechnet gerade</b>, die Zahl der Kerne und <b>Heute gerechnet</b>, also wie lange dein PC heute schon gearbeitet hat. Mit <b>CPU pausieren</b> hältst du kurz an.</li>
          <li><b>Leistung</b> in it/s. Nach dem Start dauert es bei den Kernen meist 20 bis 25 Minuten bis zum ersten Messwert, gerechnet wird schon vorher.</li>
          <li><b>Kerne</b> mit dem Stromverbrauch von Prozessor und Nvidia-Grafikkarte in <b>Watt</b>, falls dein PC ihn meldet. An der Steckdose ist es mehr.</li>
          <li><b>Deine Lösungen</b> in dieser Epoche. Eine Epoche dauert eine Woche und beginnt mittwochs um 12:00 Uhr UTC neu.</li>
          <li><b>Kurs</b> von QUBIC in Dollar und Euro.</li></ul>
        <p>Schließt du das Fenster, rechnet Qubic@home weiter. Du findest es als Symbol neben der Uhr. Ein Rechtsklick darauf zeigt <b>Öffnen</b>, <b>Pause / Weiter</b> und <b>Beenden</b>.</p>`,
        img(L, '5-home.png', 'Startseite der App')))
      + S('when', `
        ${row(`<p>Unter <b>Einstellungen › Wie viel und wann</b> legst du fest, wie stark und wann dein PC rechnet:</p><ul class="g-list">
          <li><b>Kerne:</b> Mit dem Regler wählst du, wie viele Prozessorkerne rechnen dürfen. Weniger Kerne heißt: leiser, kühler, weniger Strom.</li>
          <li><b>Nur, wenn ich den PC nicht benutze:</b> Qubic@home rechnet erst, wenn du eine Weile weder Maus noch Tastatur benutzt hast.</li>
          <li><b>Nach Zeitplan:</b> zum Beispiel nur nachts.</li>
          <li><b>Grafikkarte mitrechnen lassen</b> (Nvidia oder AMD), auf Wunsch nur, wenn du den PC nicht benutzt, und nie während eines Spiels im Vollbild.</li></ul>
          <p>Klicke danach auf <b>Speichern</b>.</p>`,
          img(L, 'when.gif', 'Animation: Kerne einstellen und „Nur, wenn ich den PC nicht benutze“ wählen', 'Kerne verringern, „Nur, wenn ich den PC nicht benutze“ wählen, speichern'))}`)
      + S('who', row(`
        <p>Unter <b>Einstellungen › Für wen</b> änderst du jederzeit, wohin die Belohnung geht:</p><ul class="g-list">
          <li><b>Ändern:</b> zwischen <i>Für mich</i> und <i>Für ein Projekt</i> wechseln oder die Adresse ändern.</li>
          <li><b>Kerne verteilen:</b> mit <b>+ Empfänger</b> bis zu zwei weitere Empfänger mit fester Kernzahl hinzufügen.</li>
          <li><b>Den Entwickler unterstützen:</b> die Zahl der Kerne für den Entwickler einstellen, auch 0.</li></ul>
        <p>Klicke danach auf <b>Speichern</b>.</p>
        <h3>Was bringt das?</h3>
        <p>Wie viel eine Rechenleistung ungefähr einbringt, zeigt der Ertragsrechner von qubic.li: <a href="https://platform.qubic.li/earnings" target="_blank" rel="noopener">platform.qubic.li/earnings</a>. Gib dort die Leistung in <b>it/s</b> ein, die Qubic@home auf der Startseite anzeigt. In der App kommst du unter <b>Einstellungen › Info</b> mit <b>Rechner bei qubic.li</b> direkt dorthin.</p>
        <p>So kannst du abschätzen, ob sich das Rechnen <i>für dich</i> lohnt oder ob du die Belohnung lieber <i>einem Projekt</i> gibst: Das Projekt bekommt für dieselbe Leistung denselben Betrag. Die Werte sind Schätzungen von qubic.li und schwanken mit dem Netzwerk und dem Kurs; den Strom rechnet der Rechner nicht mit.</p>`,
        img(L, '7-settings-recipients.png', 'Einstellungen: Für wen')))
      + S('more', row(`
        <p>Unter <b>Meine Rechner</b> steuerst du von einem PC aus weitere Rechner:</p>
        <h3>Einen PC in deinem Netzwerk</h3><ol class="g-list">
          <li>Installiere Qubic@home auch auf dem anderen PC.</li>
          <li>Dort: Ist die App neu, klicke bei der Einrichtung unten auf <b>Von anderem PC einrichten</b>. Sonst öffne <i>Meine Rechner</i> und klicke auf <b>Kopplungscode anzeigen</b>.</li>
          <li>Fragt Windows, ob Qubic@home im Netzwerk kommunizieren darf, erlaube es für <b>private Netzwerke</b>.</li>
          <li>Auf deinem PC: <i>Meine Rechner</i> › <b>+ Rechner hinzufügen</b> › <b>PC in meinem Netzwerk</b>. Rechnernamen und Code eintragen, <b>Koppeln</b>.</li></ol>
        <h3>Einen gemieteten Linux-Server</h3>
        <p><b>+ Rechner hinzufügen</b> › <b>Gemieteter Linux-Server</b>. Die App richtet den Server per SSH selbst ein. Prüfe vorher, ob dein Anbieter Mining erlaubt.</p>
        <p class="muted small">Alle Einzelheiten stehen im <a href="${HANDBOOK.de}" target="_blank" rel="noopener">Benutzerhandbuch</a>.</p>`,
        img(L, '8-servers.png', 'Meine Rechner')))
      + S('faq', `
        <details class="g-faq"><summary>Merke ich das beim Arbeiten oder Spielen?</summary><p>Ab Werk rechnet Qubic@home mit der Hälfte der Kerne, du hast also noch Luft. Willst du gar nichts merken, wähle <i>Nur, wenn ich den PC nicht benutze</i>. Die Grafikkarte ruht ab Werk, solange ein Programm im Vollbild läuft.</p></details>
        <details class="g-faq"><summary>Muss ich etwas aktualisieren?</summary><p>Den Miner nicht: Qubic@home holt neue, geprüfte Versionen selbst. Gibt es eine neue Version der App, steht links <b>Neue Version … ↗</b>. Klick darauf, lade die Datei herunter und installiere sie einfach über die alte. Deine Einstellungen bleiben erhalten.</p><p>Windows meldet dabei <i>Bereits installiert</i>. Übernimm die Vorauswahl mit <b>Weiter</b>, klicke auf <b>Deinstallieren</b> und dann auf <b>Beenden</b>; danach geht die Installation weiter. Den Haken bei <i>Lösche die Anwendungsdaten</i> lässt du leer.</p></details>
        <details class="g-faq"><summary>Brauche ich ein Konto bei qubic.li?</summary><p>Nein. Der Miner rechnet im Pool von qubic.li, und qubic.li zahlt direkt an deine Qubic-Adresse aus. Ein Konto ist freiwillig.</p></details>
        <details class="g-faq"><summary>Wo bekomme ich eine Qubic-Adresse?</summary><p>Mit einer Qubic-Wallet. Die Wallet zeigt dir deine öffentliche ID (60 Großbuchstaben). Nur diese ID trägst du in Qubic@home ein, niemals den Seed.</p></details>
        <details class="g-faq"><summary>Mein Computer wird nicht unterstützt</summary><p>Der Prozessor muss AVX2 beherrschen. Du kannst die Einrichtung trotzdem abschließen und von diesem PC aus andere Rechner oder Server steuern.</p></details>
        <details class="g-faq"><summary>Steht die Leistung bei 0?</summary><p>Nach dem Start ist das normal: Dein PC rechnet meist schon, aber der erste Messwert kommt bei den Kernen erst, wenn der erste Auftrag fertig ist, meist nach 20 bis 25 Minuten. App 0.0.5 zeigt in dieser Zeit noch „in der Warteschlange“. Lass den Miner einfach laufen. Später kann er auch wirklich warten: Der Pool verteilt die Arbeit in Schüben, und dazwischen ruht der Miner, ohne Strom zu verbrauchen. Stand Ende Dezember 2026 sind die Pausen länger als sonst: Laut qubic.li lässt sich mit dem aktuellen Qubic-Algorithmus kaum sinnvoll minen, weil das Endergebnis weitgehend vom Zufall abhängt. Es kommt aber immer wieder Arbeit, und dein PC rechnet dann von selbst weiter.</p></details>
        <p>Mehr Antworten im <a href="${HANDBOOK.de}" target="_blank" rel="noopener">Benutzerhandbuch</a>.</p>`)
      + S('remove', `
        <div class="g-cols">
          <div class="card"><h3>Windows</h3><p>Rechtsklick auf das Symbol neben der Uhr › <b>Beenden</b>. Dann <i>Einstellungen › Apps › Installierte Apps</i>, bei <b>Qubic@home</b> auf <b>…</b> und <b>Deinstallieren</b>.</p>
            <p class="muted small">Deine Einstellungen bleiben für eine spätere Neuinstallation erhalten. Willst du auch sie löschen, entferne den Ordner <code>%LOCALAPPDATA%\\Qubic@home</code>.</p></div>
          <div class="card"><h3>Linux</h3><p><b>.deb:</b> Programm beenden, dann im Terminal <code>sudo apt remove qubic-home</code>.</p>
            <p><b>.AppImage:</b> Programm beenden und die Datei löschen.</p></div>
        </div>`);

    return toc
      + S('about', `
        <p class="g-lead">With Qubic@home your computer helps train Aigarth, the open AI of the Qubic network, in its spare time. You install a program, choose who you compute for, and click <b>Join</b>. That's all.</p>
        <div class="g-cols">
          <div class="card"><h3>What you need</h3><ul class="g-list">
            <li>A PC with <b>Windows 10 or 11</b> (64-bit) or <b>Linux</b> (e.g. Ubuntu)</li>
            <li>A processor with <b>AVX2</b>. Almost all computers from about 2015 on have it. The program checks this itself on first start.</li>
            <li>An internet connection</li>
            <li><i>Optional:</i> your own <b>Qubic address</b> (public ID, 60 capital letters) if the rewards should go to you. Without an address you compute for a project.</li>
          </ul></div>
          <div class="card"><h3>Good to know</h3><ul class="g-list">
            <li>Qubic@home is free and ad-free.</li>
            <li>No account, no registration.</li>
            <li>You will earn little, often less than the electricity costs. People join to support the cause, like SETI@home back in the day.</li>
          </ul></div>
        </div>
        <p class="g-warn"><b>Never enter your seed</b>, neither in the app nor on any website. Qubic@home never asks for it. Anyone who does is a scammer.</p>`)
      + S('download', `
        <p>Download the file for your system. It comes directly from GitHub, where the program's source code is also published. If you use Windows (start menu with the Windows logo), take the first button.</p>
        <div id="g-dl" class="g-dl"><p class="muted">${t.dl_loading}</p></div>`)
      + S('windows', `
        <ol class="g-steps">
          <li><h3>Download the file</h3>
            <p>Click <b>Download for Windows</b> above. Your browser saves the file <code>Qubic@home_…_x64-setup.exe</code> in your <i>Downloads</i> folder.</p>
            <p class="g-note">Does the browser say the file "isn't commonly downloaded"? That is normal for new programs. Choose <b>Keep</b>. In Microsoft Edge you find it via the three dots <b>…</b> next to the message.</p></li>
          <li><h3>Open the file</h3>
            <p>Open your <i>Downloads</i> folder and double-click the file. Or click <b>Open file</b> in the browser's download list.</p></li>
          <li><h3>Blue window "Windows protected your PC"</h3>
            <p>Windows shows this for programs that do not (yet) have a paid publisher certificate. Click <b>More info</b> and then <b>Run anyway</b>.</p>
            ${smartscreen(t)}
            <p class="g-note">Only open files you downloaded from this page.</p></li>
          <li><h3>Install</h3>
            <p>The installer opens. Click <b>Next</b>, and at the destination folder <b>Next</b> again: this starts the installation. When it is complete, click <b>Next</b> once more and finally <b>Finish</b>. Leave <i>Run Qubic@home</i> ticked.</p>
            <p>You don't need administrator rights: Qubic@home is installed for your user account only.</p></li>
          <li><h3>Done</h3>
            <p>Qubic@home starts and guides you through the setup (see <a href="#" data-goto="g-setup">First start</a>). Later you find it in the <b>start menu</b> and as a small icon <b>next to the clock</b> at the bottom right (possibly behind the arrow <b>^</b>).</p></li>
        </ol>
        <details class="g-faq"><summary>My antivirus reports something</summary>
          <p>Some antivirus programs classify all mining programs as "potentially unwanted", including the official qubic.li program that Qubic@home downloads for you. Before every start, Qubic@home checks the digital signature and checksum of that program, so nobody can slip in a different one.</p>
          <p>If <i>Windows Security</i> blocks the miner: open <i>Windows Security › Virus &amp; threat protection › Protection history</i>, click the entry and choose <b>Allow</b> or <b>Allow on device</b> under <i>Actions</i>. Only do this if you got Qubic@home from this page.</p></details>`)
      + S('linux', `
        <div class="g-cols">
          <div class="card"><h3>Ubuntu, Debian, Linux Mint: .deb</h3><ol class="g-list">
            <li>Download the file <b>Linux: .deb</b> above.</li>
            <li>Open a terminal (<kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>T</kbd>) and type:
              <pre>cd ~/Downloads
sudo apt install ./Qubic*_amd64.deb</pre>
              Your password is not shown while typing. That is normal, just type it and press <kbd>Enter</kbd>.</li>
            <li>Start <b>Qubic@home</b> from the application menu.</li>
          </ol></div>
          <div class="card"><h3>All others: .AppImage</h3><ol class="g-list">
            <li>Download the file <b>Linux: .AppImage</b> above.</li>
            <li>Right-click the file › <i>Properties</i> › allow <b>Run as a program</b>. Or in a terminal:
              <pre>chmod +x ~/Downloads/Qubic*.AppImage</pre></li>
            <li>Double-click the file to start Qubic@home.</li>
          </ol>
          <p class="muted small">Nothing happens? Newer Ubuntu versions often lack <code>libfuse2</code>: <code>sudo apt install libfuse2t64</code> (Ubuntu 24.04 and later) or <code>sudo apt install libfuse2</code> (older).</p></div>
        </div>`)
      + S('setup', `
        ${row(`<p>On first start, Qubic@home guides you through the setup in four short steps. The animation shows the whole process, here with the choice <i>For a project</i>.</p>`,
          img(L, 'setup.gif', 'Animation: setup on first start', 'The whole process in 20 seconds'))}
        <ol class="g-steps">
          <li>${row(`<h3>Welcome</h3><p>Choose your language and click <b>Next</b>.</p>`, img(L, '1-welcome.png', 'Welcome to Qubic@home'))}</li>
          <li>${row(`<h3>Can your PC join?</h3><p>The program checks your computer. If it says <b>"Yes, your PC can join."</b>, click <b>Next</b>.</p>
            <p class="muted small">If your processor is not suitable, you can still finish the setup and control other computers from this PC.</p>`, img(L, '2-check.png', 'Computer check'))}</li>
          <li>${row(`<h3>Who do you want to compute for?</h3><p>Tick one or both boxes:</p><ul class="g-list">
            <li><b>For me:</b> paste your Qubic address (public ID from your wallet, 60 capital letters). Your rewards go there.</li>
            <li><b>For a project:</b> pick a project from the list. You don't need an address of your own.</li>
            <li><b>Both:</b> the cores are split half and half. You can change that later.</li>
            <li><b>Support the developer AndyQus:</b> from 6 released cores on, 1 core computes for the developer of Qubic@home. Untick it if you don't want that.</li></ul>
            <p>Then click <b>Join</b>.</p>
            <p class="g-warn small">Only the public ID, <b>never the seed</b>.</p>`, img(L, '3-who.png', 'Who do you want to compute for?'))}</li>
          <li>${row(`<h3>Done!</h3><p>Click <b>OK</b>. Qubic@home now computes and will start with your computer. By default it always computes, using half of the processor cores.</p>`, img(L, '4-done.png', 'Done'))}</li>
        </ol>`)
      + S('home', row(`
        <p>The home page shows what your PC is doing:</p><ul class="g-list">
          <li><b>Computing</b>, the number of cores and <b>Computed today</b>, i.e. how long your PC has already worked today. <b>Pause CPU</b> stops it for a while.</li>
          <li><b>Performance</b> in it/s. After a start the first reading for the cores usually takes 20 to 25 minutes; your PC is already computing before that.</li>
          <li><b>Cores</b> with the power draw of the processor and an Nvidia graphics card in <b>watts</b>, if your PC reports it. The wall socket shows more.</li>
          <li><b>Your solutions</b> in this epoch. An epoch lasts one week and restarts every Wednesday at 12:00 UTC.</li>
          <li><b>Price</b> of QUBIC in dollars and euros.</li></ul>
        <p>If you close the window, Qubic@home keeps computing. You find it as an icon next to the clock. Right-click it for <b>Open</b>, <b>Pause / Resume</b> and <b>Quit</b>.</p>`,
        img(L, '5-home.png', 'Home page of the app')))
      + S('when', `
        ${row(`<p>Under <b>Settings › How much and when</b> you decide how hard and when your PC computes:</p><ul class="g-list">
          <li><b>Cores:</b> use the slider to choose how many processor cores may compute. Fewer cores means quieter, cooler, less power.</li>
          <li><b>Only when I am not using the PC:</b> Qubic@home only computes after you haven't used mouse or keyboard for a while.</li>
          <li><b>On a schedule:</b> for example only at night.</li>
          <li><b>Let the graphics card compute too</b> (Nvidia or AMD), optionally only when you're not using the PC, and never during a full-screen game.</li></ul>
          <p>Then click <b>Save</b>.</p>`,
          img(L, 'when.gif', 'Animation: set cores and choose "Only when I am not using the PC"', 'Reduce cores, choose "Only when I am not using the PC", save'))}`)
      + S('who', row(`
        <p>Under <b>Settings › Recipients</b> you can change at any time where the rewards go:</p><ul class="g-list">
          <li><b>Change:</b> switch between <i>For me</i> and <i>For a project</i> or change the address.</li>
          <li><b>Split cores:</b> add up to two more recipients with a fixed number of cores via <b>+ Recipient</b>.</li>
          <li><b>Support the developer:</b> set the number of cores for the developer, 0 is fine too.</li></ul>
        <p>Then click <b>Save</b>.</p>
        <h3>What does it earn?</h3>
        <p>The qubic.li earnings calculator shows roughly what a given performance earns: <a href="https://platform.qubic.li/earnings" target="_blank" rel="noopener">platform.qubic.li/earnings</a>. Enter the performance in <b>it/s</b> that Qubic@home shows on its home page. In the app, <b>Settings › Info</b> › <b>Calculator at qubic.li</b> takes you there directly.</p>
        <p>This helps you judge whether computing <i>for yourself</i> is worth it or whether you would rather give the reward <i>to a project</i>: the project receives the same amount for the same performance. The figures are estimates by qubic.li and vary with the network and the price; electricity costs are not included.</p>`,
        img(L, '7-settings-recipients.png', 'Settings: recipients')))
      + S('more', row(`
        <p>Under <b>My computers</b> you control further computers from one PC:</p>
        <h3>A PC on your network</h3><ol class="g-list">
          <li>Install Qubic@home on the other PC too.</li>
          <li>There: if the app is new, click <b>Set up from another PC</b> at the bottom of the setup. Otherwise open <i>My computers</i> and click <b>Show pairing code</b>.</li>
          <li>If Windows asks whether Qubic@home may communicate on the network, allow it for <b>private networks</b>.</li>
          <li>On your PC: <i>My computers</i> › <b>+ Add computer</b> › <b>PC on my network</b>. Enter computer name and code, click <b>Pair</b>.</li></ol>
        <h3>A rented Linux server</h3>
        <p><b>+ Add computer</b> › <b>Rented Linux server</b>. The app sets up the server via SSH by itself. Check first whether your provider allows mining.</p>
        <p class="muted small">All details are in the <a href="${HANDBOOK.en}" target="_blank" rel="noopener">user guide</a>.</p>`,
        img(L, '8-servers.png', 'My computers')))
      + S('faq', `
        <details class="g-faq"><summary>Will I notice it while working or gaming?</summary><p>By default Qubic@home uses half of the cores, so you still have headroom. If you don't want to notice anything, choose <i>Only when I am not using the PC</i>. By default the graphics card rests while a program runs full screen.</p></details>
        <details class="g-faq"><summary>Do I have to update anything?</summary><p>Not the miner: Qubic@home fetches new, verified versions itself. When there is a new app version, <b>New version … ↗</b> appears on the left. Click it, download the file and simply install it over the old one. Your settings are kept.</p><p>On Windows the installer says <i>Already Installed</i>. Accept the preselected option with <b>Next</b>, click <b>Uninstall</b> and then <b>Close</b>; the installation then continues. Leave <i>Delete the application data</i> unticked.</p></details>
        <details class="g-faq"><summary>Do I need a qubic.li account?</summary><p>No. The miner computes in the qubic.li pool, and qubic.li pays directly to your Qubic address. An account is optional.</p></details>
        <details class="g-faq"><summary>Where do I get a Qubic address?</summary><p>With a Qubic wallet. The wallet shows your public ID (60 capital letters). Only enter this ID in Qubic@home, never the seed.</p></details>
        <details class="g-faq"><summary>My computer is not supported</summary><p>The processor must support AVX2. You can still finish the setup and control other computers or servers from this PC.</p></details>
        <details class="g-faq"><summary>Performance is at 0?</summary><p>After a start that is normal: your PC is usually already computing, but the first reading for the cores only appears once the first job is finished, usually after 20 to 25 minutes. App 0.0.5 still says "in the queue" during that time. Just leave the miner running. Later it may also really be waiting: the pool hands out work in bursts, and in between the miner rests without using power. As of late December 2026 the breaks are longer than usual: according to qubic.li, meaningful mining is hardly possible with the current Qubic algorithm, because the final result is largely random. Work still keeps coming in from time to time, and your PC then resumes computing by itself.</p></details>
        <p>More answers in the <a href="${HANDBOOK.en}" target="_blank" rel="noopener">user guide</a>.</p>`)
      + S('remove', `
        <div class="g-cols">
          <div class="card"><h3>Windows</h3><p>Right-click the icon next to the clock › <b>Quit</b>. Then <i>Settings › Apps › Installed apps</i>, click <b>…</b> next to <b>Qubic@home</b> and <b>Uninstall</b>.</p>
            <p class="muted small">Your settings are kept for a later reinstall. To delete them too, remove the folder <code>%LOCALAPPDATA%\\Qubic@home</code>.</p></div>
          <div class="card"><h3>Linux</h3><p><b>.deb:</b> quit the program, then in a terminal <code>sudo apt remove qubic-home</code>.</p>
            <p><b>.AppImage:</b> quit the program and delete the file.</p></div>
        </div>`);
  }

  // Neueste Version von GitHub (öffentliche API, ohne Anmeldung). Ergebnis 10 Minuten im Tab zwischenspeichern.
  let release; // undefined = noch nicht gefragt, null = keins gefunden
  async function latestRelease() {
    if (release !== undefined) return release;
    try {
      const c = JSON.parse(sessionStorage.getItem('ah.release') || 'null');
      if (c && Date.now() - c.at < 600000) return (release = c.data);
    } catch { /* kaputter Eintrag */ }
    try {
      const r = await fetch(`https://api.github.com/repos/${REPO}/releases/latest`, { headers: { accept: 'application/vnd.github+json' } });
      if (!r.ok) throw new Error(String(r.status));
      const j = await r.json();
      const find = (re) => (j.assets || []).find((a) => re.test(a.name));
      const pick = (a) => (a ? { url: a.browser_download_url, name: a.name, size: a.size } : null);
      release = { version: String(j.tag_name || '').replace(/^v/, ''), win: pick(find(/setup\.exe$/i)), deb: pick(find(/\.deb$/i)), appimage: pick(find(/\.AppImage$/i)) };
      if (!release.win && !release.deb && !release.appimage) release = null;
    } catch {
      release = null;
    }
    try { sessionStorage.setItem('ah.release', JSON.stringify({ at: Date.now(), data: release })); } catch { /* privates Fenster */ }
    return release;
  }

  const esc = (s) => String(s ?? '').replace(/[&<>"']/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[c]));
  const mb = (n) => `${(n / 1048576).toFixed(0)} MB`;

  async function renderDownloads(lang) {
    const box = document.getElementById('g-dl');
    if (!box) return;
    const t = T[lang];
    const rel = await latestRelease();
    if (document.getElementById('g-dl') !== box) return; // inzwischen neu gezeichnet (Sprache gewechselt)
    if (!rel) {
      box.innerHTML = `<div class="g-dl-btns">
          <a class="g-btn g-primary" href="${RELEASES}" target="_blank" rel="noopener"><b>${t.dl_win}</b><span>${t.dl_win_sub}</span></a>
          <a class="g-btn" href="${RELEASES}" target="_blank" rel="noopener"><b>${t.dl_deb}</b><span>${t.dl_deb_sub}</span></a>
          <a class="g-btn" href="${RELEASES}" target="_blank" rel="noopener"><b>${t.dl_appimage}</b><span>${t.dl_appimage_sub}</span></a></div>
        <p class="g-note">${t.dl_soon} <a href="${RELEASES}" target="_blank" rel="noopener">${t.dl_soon_link}</a>.</p>`;
      return;
    }
    const btn = (a, title, sub, primary) => (a
      ? `<a class="g-btn${primary ? ' g-primary' : ''}" href="${esc(a.url)}" rel="noopener"><b>${title}</b><span>${sub} · ${mb(a.size)}</span></a>` : '');
    box.innerHTML = `<div class="g-dl-btns">${btn(rel.win, t.dl_win, t.dl_win_sub, true)}${btn(rel.deb, t.dl_deb, t.dl_deb_sub)}${btn(rel.appimage, t.dl_appimage, t.dl_appimage_sub)}</div>
      <p class="muted small">${t.dl_version} ${esc(rel.version)} · <a href="${RELEASES}" target="_blank" rel="noopener">${t.dl_all}</a></p>`;
  }

  let drawn = null;
  window.renderGuide = (el, lang) => {
    if (drawn === lang) return;
    drawn = lang;
    el.innerHTML = content(lang);
    renderDownloads(lang);
  };

  // Inhaltsverzeichnis und interne Links: scrollen, ohne die Adresse (#anleitung) zu ändern
  document.addEventListener('click', (e) => {
    const b = e.target.closest('[data-goto]');
    if (!b) return;
    e.preventDefault();
    document.getElementById(b.dataset.goto)?.scrollIntoView({ behavior: 'smooth', block: 'start' });
  });
})();
