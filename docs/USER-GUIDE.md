**English** · [Deutsch](USER-GUIDE.de.md)

# Qubic@home – User Guide

With Qubic@home your computer contributes to an open AI in its spare time. No technical knowledge required.

## Get started in three steps

1. **Download and launch.** Download the program from the official page and run it. It checks automatically whether your computer is compatible.
2. **Choose who you compute for.** You can tick one or both options.
   - *For me*: Enter your Qubic address. That is where your rewards go. If you have an account on qubic.li, you can enter your personal token below *I have a qubic.li account* (optional, see *FAQ*).
   - *For a project*: Choose a project from the list, for example developers you want to support.
   - *Both*: Cores are split 50/50 to start. You can change this later under *Settings › Recipients*.
   - *Support the developer AndyQus* is ticked by default: from 6 released cores on, 1 core computes for the developer AndyQus. You can change this at any time.
3. **Click "Join".** Done. The program now starts with your computer and runs as a small icon next to the clock.

## What you see

The window opens nearly full screen, with a small margin from the edges and without covering the taskbar, but no larger than on a 26-inch monitor (1920 × 1200). On very large or wide monitors (e.g. 49 inches) it appears centred with space on the left and right. You can resize or maximise it at any time.

**New version:** If a newer version of the app is available on GitHub, a yellow notice **New version …** appears on the home page to the right of the status display (a click opens *Settings › Info* with the **Download** button), and **New version … ↗** appears on the left below the version number (a click opens the download page directly in the browser). Download the installer and install it over the old version. Your settings are kept. The app checks at startup and once an hour while running, but never installs anything on its own.

**New qli client:** Right next to it, a second yellow notice **New qli client …** appears when qubic.li has published a newer mining client than the one running (a click opens *Settings › Info*). You don't need to do anything: the app installs the new client by itself, usually within a few minutes (on Wednesdays around the epoch change at 12:00 UTC it checks every 2 minutes). Once it runs, the notice disappears.

**ⓘ symbols:** In many places you will see a small round **ⓘ**. Hover your mouse over it (or press Tab to reach it) – a short explanation appears. This keeps the interface clean while still making detailed notes available at any time.

At the bottom left of the navigation you can see your team, below it the installed version with a yellow **Beta** badge (Qubic@home is still a beta version: features may change, bugs are possible), and at the very bottom the language switch **Deutsch | English** (takes effect immediately and is saved).

- **Home** (top to bottom):
  - whether your computer is currently computing, with two buttons in the top right: *Pause CPU* / *Resume CPU* and, if the graphics card is set to compute, *Pause GPU* / *Resume GPU*. A paused part is yellow (*Resume CPU* / *Resume GPU*), a computing part green. Both are independent: pausing the graphics card does not interrupt the cores and vice versa. If you have paused everything via the icon next to the clock, both show "Resume"; clicking one starts only that part. Next to the status is what the graphics card is currently doing, e.g. "computing" or "resting, a program is running full screen". When it is computing, the performance section shows how much comes from the cores and how much from the graphics card. "Computing – first reading usually after 20 to 25 minutes" means: the cores are already working, but the first job is not finished yet; until then the performance shows "–". "Running – in the queue for 12 min" means: the miner and its worker processes are running, but qubic.li is not sending tasks right now and the CPU is at rest. A few minutes are normal, see *FAQ*. "No slot at the qubic.li gateway" means: the miner gets no connection there because the gateway is full or unreachable; it keeps trying by itself. After that you see **Computed today: 3 h 10 min of 4 h** ⓘ: how long this PC has really computed today, out of the time the miner was running. The rest was waiting for tasks, pauses are not counted;
  - a yellow notice when there is a new mining client: "New mining client … is being installed" (the miner then restarts briefly) and for a day afterwards "Mining client updated: old → new". You do not need to do anything. With "(mandatory update)" qubic.li requires the new version, usually for the new epoch;
  - below that **Cores** ⓘ with a line such as **CPU 65 W · GPU 180 W** (the power the processor and graphics card are drawing right now, with all running programs; the wall socket shows more because mainboard, fans, screen and power supply are not included; the graphics card appears only for Nvidia and while it is computing; if your PC reports no values, the line is missing, which is normal on many Linux PCs and virtual servers), **Performance** (it/s) with a small chart of the last 10 minutes beside it, **Your solutions (epoch)** ⓘ (all solutions of this PC in the current epoch; the number survives a miner or app restart and resets only when the new epoch begins; if it shows 0, a line reminds you that qubic.li pays by work points, see *FAQ*), **Epoch** ⓘ with a progress bar and time remaining until Wednesday 12:00 UTC, **Price** ⓘ;
  - the task the entire network is currently training (heading e.g. "Bitcoin direction, hour by hour"), in small tiles like the row above. Behind every **ⓘ** is a brief explanation: hover your mouse or tap it (also reachable by Tab). The ⓘ next to the heading explains how the task works.

    | Tile | What it shows |
    | --- | --- |
    | Colony call now | shared prediction of all miners (not your PC's) for the current hour, ▲ up or ▼ down; next to it the time, below it the call for the hour after |
    | Maximum errors (of 8,760) | how often a network may call wrong over a year of hourly values to be accepted |
    | Live hours this epoch | how many real, new Bitcoin hours have already gone into grading (of 168) |
    | Solutions in the network (epoch) | all accepted networks of all miners; below **Your share**, e.g. "1 : 193,436" = about one in 193,436 solutions comes from your PC; as long as your PC has none yet, it says "Your PC: 0" |
    | Your solutions per hour | average over the time your PC has really computed this epoch (without waiting for tasks), only after 1 hour of computing time; below that the current value for the whole network |

    All numbers apply to the current epoch. Shortly after the epoch changes, "Solutions in the network" shows: "Network figures for the new epoch arrive in a few minutes".
  - *What your PC is doing*: on the left, always the last 13 lines from the miner log. New lines scroll up from the bottom roughly once a second, a few seconds behind the real log. Miner lines are green. Each line starts with **[CPU]** or **[GPU]** depending on whether it comes from the processor cores or the graphics card. Yellow lines come from Qubic@home itself, e.g. why the miner was paused or restarted with a different number of cores. **Open console** shows the full log live in a separate window (Windows: PowerShell, Linux: terminal). You can close the window at any time; the miner keeps computing. To the right is the animation you chose under *Settings › Info*: **Neurons** or **Brain** (see below); click on it to show it large.
  - *All your computers*, if you have set up rented servers;
  - at the very bottom, who you are computing for, if you are computing for a project or splitting cores. What you have received is shown under *Payouts*.
- **Neurons** or **Brain** (second menu item): which of the two animations is shown is chosen under *Settings › Info › Animation* with a button. The menu item and heading are named after the chosen animation; the level (*Lively*, *Economy*, *Still image*) applies to both.
- **Neurons:** a living picture of what your computers do. Aigarth miners train neural networks; the animation shows such a network with 10,000 neurons, from the inputs (left) to the output (right). The look and idea come from the "ann-visualizer" by Christos Dukakis, one of the first tools of the Qubic community; the link next to the heading opens his project in the browser. It is a **sample network, not the real network of your miner** – the miner does not expose that. What drives it is real:
  - **All your computers build the network together** from left to right. The more performance they deliver together (it/s), the faster it grows, but deliberately slowly as in the original: at 1,000 it/s about 3 minutes per network, very powerful computers about 1 minute, slow ones up to 10 minutes.
  - **Each computer has a colour:** this PC red, the others cyan, orange, green, blue, pink … The legend at the bottom left shows colour, name, performance, cores and solutions of the epoch per computer (on the home page only if you have multiple computers). Those with more performance build more neurons; their colour appears more often.
  - **Grey** are all neurons and connections, **coloured** everything the tip of the network depends on. Neurons that newly appear pulse briefly.
  - When a network is finished it pauses briefly, then a new one begins – just like the miner, which constantly tries new networks.
  - **When a computer finds a solution**, the network lights up as a wave in its colour; a **rejected solution** lights up purple. Building continues: the network always reaches the right edge, then fades over about 10 seconds and a new one begins.
  - **Mouse over a neuron** (large view): yellow shows what it depends on; purple shows what depends on it; and its number.
  - When no computer is computing, the picture is dimmed and still. Only a computer that reports performance counts as "computing": if the miner is running but at 0 it/s or "–" (e.g. after a start until the first reading appears, or when the pool is not distributing work), the network does not grow.
  - **Level** (buttons top right, also applies to the home page, is saved): **Lively** – full animation like the original; **Economy** – the network keeps growing, colours and solutions remain real, but without pulsing during build-up; **Still image** – the finished network without movement, uses no computing time.
- **Brain:** a view inside a brain, over the whole area – as if zoomed in. A symbol for your computers training neural networks, not your miner's real network.
  - **Visible:** a black space, about 1,000 neurons as small spheres (larger and brighter in front, smaller and fainter in the back), a fine mesh of connections and some long nerve pathways running off the edges – all in subtle red like the Neurons animation. Lightning above it flashes brightly.
  - **Neurons fire:** a neuron lights up, bright branching lightning zips to its neighbours, which may fire on. When a bolt hits a nerve pathway, it races along it across the whole picture.
  - **How much fires follows the performance** of all your computers together, but compressed: a notebook with a few hundred it/s shows calm, clearly visible activity (about 6 impulses per second), a normal PC with 1,000 it/s about 10, a very powerful computer with 100,000 it/s flickers strongly (about 26, with long cascades and more activity along the nerve pathways). The top right shows the current number of impulses.
  - **Colours:** Lightning flashes brightly in the colour of the computer driving it, with a brightened core: this PC in strong red like the Neurons animation, other computers cyan, orange, green, blue, pink … (same colours as in *Neurons* and in the legend). The underlying network is a muted red; the lightning stands out brightly from it. **All your computers count together:** their performance is added; the more computers are running, the more the brain fires, and those with more performance appear more often.
  - **Solution:** a golden wave spreads from a point through the whole picture, with lightning. **Rejected solution:** a faint purple wave.
  - When no computer is computing, the picture is dimmed and still. *Economy* shows half as many impulses at a lower frame rate; *Still image* shows only the resting picture.

  The other computers' values are fetched every 15 seconds; a solution there appears with a short delay. The animation uses little computing time (Lively about 2 % of a core, Economy about 1 %) and pauses as soon as you open another page or minimise the window. If you have "turn off animations" or "reduce motion" enabled in Windows or Linux, it shows only the finished network as a still image.
- **World map:** how many participants from each country are registered, even if they are not computing right now. Above it are the same key figures of all participants as at the top of the server web page: *Epoch*, *Connected now*, *Computing now*, *Total performance* and *Registered devices*, each explained behind the ⓘ. Participants without a team and without a country are shown as "Anonymous (symbolic)" at the Maldives, which is not their location. The map shows all countries with their borders; countries with participants are green – the deeper the green, the more participants. Hover your mouse over a country to see its name and count. Very small countries (e.g. Singapore, Liechtenstein) appear as a dot. Only with your consent and only the country: no city, no location, no name. **Open on the server page ↗** below the map shows the same map in the browser.
- **Payouts** (only in "For me" mode):
  - four tiles at the top: **Received this year** (EUR value, below that the QUBIC amount, number of transfers, in Germany how close you are to the €256 exemption limit), **Received this month**, **Received in total** (since the app started counting) and **Last payout**;
  - **By year and month**: Choose the year at the top right; each button shows the yearly total. The bars show the EUR value per month; hover your mouse over a bar (or select it with Tab) to see value, amount and number of transfers. Below that the same figures as a table with the year total. An * next to a value means: at least one transfer is still missing its price; it is counted in the value only once the price has been added;
  - **All transfers**: every individual payout with date, amount and value; *Save as CSV* exports them for your tax records.
- **Teams** (below the world map): all existing teams with members, current performance and confirmed solutions of the epoch, without ranks and without individual people. "Anonymous" is everyone without a team. As long as qubic.li does not provide confirmed solutions per device, this column shows "–". Map and teams refresh every 30 seconds while the view is open. If "No real data from the pool yet" is shown, the server is in demo mode; the app deliberately shows no teams then. **Open the teams on the server page ↗** opens the teams on the server's web page in the browser.
- **Settings** in five tabs:
  - *How much and when*: Cores, *Let the graphics card compute too* (off by default, below that the detected card) with *Graphics card only when I am not using the PC* (on by default), *Graphics card rests while a program runs full screen* (on by default) and *Waiting time before the graphics card starts* (10 minutes by default, 1 to 120), *When?*: Always (default), Only when I am not using the PC, or On a schedule. The set number of cores always applies whenever computing is active. *Minutes without input* (30 by default: how long nobody may have touched the mouse or keyboard before the app starts in "Only when I am not using the PC" mode; adjustable from 1 to 120), Pause on battery (2 minutes after the power cable is unplugged, so that briefly replugging does no harm) or at high load (when other programs have been busy for 3 minutes without a break; computing resumes after 1 calm minute; both pauses are off by default). While the miner is running, a new number of cores applies after about 20 seconds, so several changes in a row cause only one restart. Also adjustable: Prevent sleep while computing, Start with the computer and below it *Show the window right away* (on by default: when the app starts with Windows or Linux, the window appears immediately in front; without the tick it only runs as an icon next to the clock).
  - *Recipients*: recipients, cores for up to 2 more recipients, cores for the developer and which recipient the graphics card computes for.
  - *Team and map* (up to version 0.0.5 *Name, team and map*; the name there no longer has any effect): team, country and whether you are counted on the world map. You can enter these on every PC, see [Several PCs, one profile or several](#several-pcs-one-profile-or-several). For team you choose from the list of all existing teams (with number of members) or "Create your own team …" and enter a new name. If you type an existing name with different capitalisation, you join the existing team.
  - *Server*: address of the Qubic@home server, miner log.
  - *Info*: installed version, **Latest app version** (with the **Download** button when a newer version is available, which opens the download page on GitHub) and below that **Check now**, which immediately checks for a newer app version; separated by a line, the miner version (while updating "old → new"), **Latest version at qli** with "approved" or "not approved yet", the **Check now** button (fetches an approved new version immediately instead of waiting up to an hour) and **What do my it/s earn?** with the **Calculator at qubic.li** button (opens platform.qubic.li/earnings in the browser: enter the performance from the home page to see roughly what it earns per epoch, for you or for a project; an estimate by qubic.li, without electricity costs); after another line the server address (a click opens its web page in the browser: teams, featured projects and world map of all participants), server connection, processor, graphics card, **Animation** (buttons *Neurons* and *Brain*, *Brain* by default; takes effect immediately, without saving) and a button to the project page on GitHub (instructions, news, new versions, help). Below that, the box **Disclaimer and data sources** lists where the data shown in the app comes from (Qubic@home server, rpc.qubic.org, report.qubic.tools, European Central Bank, qubic.li, GitHub, Natural Earth) and notes that Qubic@home is an independent community project in beta, without guarantee and without financial or tax advice.

## Important for your security

- Qubic@home **never** asks for your seed. Anyone who does is a scammer.
- Download the program only from the official page.
- Your computer stays responsive: the program computes at low priority and only uses as many cores as you set (half by default). To compute only when you are not using the computer, choose *Only when I am not using the PC* under *How much and when*.

## New computer

Enter the same Qubic address on the new computer. It then takes over the team and country already entered for this address.

### Several PCs, one profile or several

The Qubic address only determines where payouts go. Team and country belong to the device:

- **Shared profile:** another PC with the same address first uses the existing profile. All these PCs count as one member of the team.
- **Own profile:** on that PC, change the team, country or the world map checkbox under *Settings › Team and map* and click *Save*. It then appears as a separate participant in the team and on the map. The other PCs keep their profile.
- **Merging again:** on the PC whose team and country should apply, click *Create transfer code* and enter the code on the other PC within 15 minutes. Both need the same Qubic address. From then on, you change the shared profile on the PC where you entered the code.

If you compute for a project, every PC always has its own profile. Rented servers have no input for team and country: if they compute for your address, they use the profile that was first entered for this address.

## Taxes (Germany only)

With the German country setting, the app warns you before the €256-per-year exemption limit is reached and creates a file for Anlage SO at year end. This is a convenience, not tax advice. In other countries the app only saves the data (date, amount, price in EUR and USD).

## FAQ

**Will I earn money from this?** Probably little, often less than the electricity cost. The app shows you this honestly. People participate because they want to support the cause, like SETI@home used to be.

**Does it work on a phone?** Mining is not possible because Apple and Google forbid it. A companion app to view and control your computers is planned but not available yet.

**Do I need to update the miner myself?** No. The app and the services on your servers fetch new versions of the qli client on their own as soon as qubic.li publishes them: hourly, on Wednesdays every 10 minutes and around the epoch change (11:50–13:00 UTC) every 2 minutes, or immediately with *Check now*. The old version keeps computing until the new one is downloaded and verified; then the miner restarts once. This can happen in the middle of an epoch.

**What do "installed automatically" and "not approved yet" mean?** The app only loads qli clients from the official qubic.li releases on GitHub and checks each file's checksum. *Installed automatically*: the newest version comes straight from there. *Not approved yet*: the operator of your Qubic@home server has switched the automatic takeover off, or GitHub provides no checksum for this version; then the app waits until the operator has checked and signed it. Either way nobody can slip the app a foreign program.

**Can I manage multiple computers?** Yes, under *My computers*: other PCs on your network (Windows or Linux, paired by code) and rented servers, as many as you like. See "Multiple computers: PCs on your network and rented servers" below.

**Do all my computers compute for the same Qubic address? How do I tell them apart?** Yes. Newly added computers have the *Like this PC* checkbox and therefore compute for the same public ID (Qubic address) as your PC. At the pool, every computer still registers with its own automatically assigned name (for example `ah3k9x7m2q`). It is shown in the detail view under *Name at pool*. In the app you tell computers apart by their name in the list: without your own input that is the computer name (for example `LIVING-ROOM-PC`), and you can change it at any time. Payouts all go to your address.

**I set "Always" and 16 cores, but the Task Manager only shows full load occasionally. Why?** "Always" only determines *when* computing happens. *Pause when other programs are busy* and *Pause on battery* under *How much and when* still apply if you have them enabled (both off by default). After every pause the miner restarts and has to queue at qubic.li again, which usually takes a few minutes. That is why the high-load pause only kicks in when other programs have been using a lot of computing power for 3 minutes continuously, and ends after 1 calm minute. The battery pause begins 2 minutes after the power cable is unplugged. The reason is shown next to the dot at the top of the home page and as a yellow line in the log. If you want the PC to compute continuously at full power, leave both ticks off. Also, the app counts logical processors (threads): with a CPU with 32 threads, 16 is half.

**Task Manager shows "Qubic@home" with high CPU. Does the app use that much?** No. Task Manager attributes the miner to the app because the app starts it. If you expand the entry you see `qli-Client` and `qli-worker-…`: that is the actual computing work. The app itself with its window uses on average about 1–2 % CPU.

**My PC goes to sleep even though the miner is computing. What to do?** Windows counts only mouse and keyboard as activity, not computing load. That is why there is a tick *Prevent sleep while computing* under *How much and when* (on by default). As long as the miner is computing, the PC stays awake; the screen may still turn off. When the miner rests (pause, outside the schedule, battery, app closed), your normal Windows sleep setting applies again, and Wake-on-LAN works as usual too. "Sleep" via the Start menu always takes effect immediately. You can verify it in a Command Prompt as administrator with `powercfg /requests`: under *SYSTEM* it then shows "Qubic@home: Mining is running". Under Linux the tick has no effect yet.

**Can my graphics card compute too?** Yes, if it is an Nvidia or AMD card. Tick *Let the graphics card compute too* under *Settings › How much and when*; below that it shows which card the app detected. You do not need to specify whether it is Nvidia or AMD – the app detects that and tells the miner. Whether the card is actually computing is shown under *Settings › Server › Miner log* in the box at miner start: "GPU: Enabled with CUDA" (or AMD) means yes, "GPU: Disabled" means no. Nvidia cards (GeForce, RTX) run via CUDA and need only an up-to-date graphics driver. AMD cards are not offered by qubic.li in every epoch; then only the CPU computes. The graphics card runs in its own miner alongside the cores' miner. Switching it on or off does not restart the cores. By default it only computes when you are not using the PC and rests while a program is running full screen (game, video). As soon as you touch the mouse or keyboard or start a game full screen, the miner releases the graphics card. After that it waits out the *waiting time* (10 minutes by default) before starting again, so it does not keep switching on and off during short breaks. The home page shows "computing" while it is computing, otherwise the reason it is resting. Note: a graphics card under full load uses a lot of power (often more than the processor) and gets warm and loud.

**Can I set how much of the graphics card is used?** No. The qubic.li miner only knows on or off for the graphics card; when it is running on the card it uses it fully. To keep it from disturbing you while gaming, there are three options: *Graphics card rests while a program runs full screen* (also detects games you play with a controller only; controllers do not count as input in Windows), *Graphics card only when I am not using the PC* and the *Pause GPU* button on the home page, e.g. for games in a window that Windows does not report as full screen.

**Do the numbers on the home page come from my PC?** Cores, performance and *Your solutions* come from your PC. In the task tiles *Your PC* refers to your computer and *Network* / *Solutions in the network* to the entire Qubic network (source: report.qubic.tools). The *Colony call* is the shared prediction of the network.

**Why does the performance show "–" after a start?** Your PC is already computing, there just is no reading yet. The cores get one large job, and the qli client only reports its performance once the first one is finished, usually after 20 to 25 minutes. Until then its own lines in the log show 0 it/s. The app therefore checks whether the worker processes use the CPU and then shows "Computing – first reading usually after 20 to 25 minutes". You can check it yourself: in Task Manager, `qli-worker-…` is then using CPU. Just leave the miner running, because a restart interrupts the job. `SHARES: 0/0` in the log does not mean that nothing counts either: with a qubic.li account you can see your PC's points in the *Work Points* column on platform.qubic.li.

**Why does "Your solutions" show 0 although my PC is computing?** Solutions and paid work are two different numbers. *Your solutions* only counts what the miner reports as a solution, and at the moment that is often 0 for the whole epoch (as of late December 2026). qubic.li pays by *work points*: they show how much work your PC has done. After the epoch qubic.li splits the pot by these points; how much you get depends on your points, the size of the pot and the work of everyone else. If the guaranteed minimum payout is higher than your share, you get the minimum. The miner does not report the points, so the app cannot show them. With a qubic.li account you can see them on platform.qubic.li in the *Work Points* column. Only miners that compute with your token appear there, so not the cores for projects or the developer. Without an account you cannot see the points, but according to qubic.li you are still paid: the payout goes to your Qubic address automatically.

**Why does my performance sometimes show 0 it/s, and why does the graphics card only run briefly?** qubic.li distributes work in bursts. The miner's worker processes register with the pool and only compute when it sends them tasks; in between they wait without consuming power. This can last from minutes to hours, and a graphics card can run at 100 % for just 30 seconds and then rest again. This is not a fault of your PC or the app. As of late December 2026 the breaks are longer than usual: according to qubic.li, meaningful mining is hardly possible with the current Qubic algorithm, because the final result is largely random. Work still keeps coming in from time to time, and your PC then resumes computing by itself. While waiting, the home page shows "Running – in the queue for …", the log shows in yellow "No work from the pool …" and, once it is computing again, "Miner is computing: … it/s" (graphics card: "Pool sends work: … it/s"). Performance always shows the current value, not the average since start. If no work arrives for more than 30 minutes in total (also across miner restarts), the home page shows "Running – no work from the pool for …" and the log shows a notice once. This is usually due to qubic.li and not your PC. Just leave the miner running; it resumes by itself as soon as work arrives. If "Running – worker process missing" appears, the miner is not starting its worker processes; if that continues for more than a few minutes, pause the miner once and let it resume.

**Do I need a qubic.li account?** No. Without an account the miner computes in the qubic.li pool and qubic.li pays out to your Qubic address. qubic.li describes this itself as "register-less". An account has one benefit: your computers then appear on platform.qubic.li and you can see performance and earnings from the pool's perspective there. Without an account the dashboard shows "0 Workers" even when your computers are working. You can register on platform.qubic.li; the *Sign up* button under *Settings › Info › qubic.li account* opens the page in the browser.

**How do I connect the app to my qubic.li account?** Log in on platform.qubic.li, open *Client setup* and there *appsettings.json*. Copy the long value after `"accessToken"` (quotes may be included; the app strips them). Enter it in the app under *Settings › Info › qubic.li account* and click *Save*. The expiry date is then shown. From its next start your own miner computes for your account; the log shows "Miner started with … cores (qubic.li account)". qubic.li pays out to the address set in your account there. Enter the same address there as in the app to keep seeing payouts under *Payouts*. The token stays on this computer. For every additional PC you enter it there yourself; servers under *My computers* compute without an account. Never share the token: whoever has it can compute under your account. *Remove* switches back to "without account".

**Do I still need my Qubic address with a token?** Yes. The token contains no address. The app still needs it to display payouts and in case the token expires: the miner then automatically switches back to computing without an account for your address.

**Do the cores for projects and the developer also compute for my account?** No. The token only applies to your own cores. The miners for a project or the developer continue to compute for their address.

**Am I computing "solo" and getting everything? Am I allowed to use qubic.li like this?** No and yes. The app starts the official qubic.li miner unchanged, and it always computes in the qubic.li pool: qubic.li distributes the tasks, submits the solutions and pays out your share, minus its fee (according to qubic.li at most 7 %; the current rate is in their dashboard). So you do not get 100 %. With and without an account are both options that qubic.li offers itself.

**Will the app keep growing over time?** No. The miner log is the only file that grows. At the start of each epoch (Wednesday 12:00 UTC) the app starts a new file. The previous epoch's file is kept as `miner.log.1` for reference; everything older is deleted. Additionally, each file is capped at 2 MB. Your solution counts and payouts are not affected.

**Can the app load tasks in advance so that the PC starts computing right away?** No, the qubic.li compute network does not allow that. It hands out work continuously in small pieces over a permanent connection, and every piece has a deadline. If the result does not arrive in time, another computer gets the piece. Tasks loaded in advance would long have been given away. After a start it can therefore take a few minutes until the first task arrives. The app keeps these waits rare: it restarts the miner only when necessary and holds back during short load peaks, brief replugging and several changes in a row. How much your PC has really computed is shown on the home page under *Cores*.

**Why does "Solutions per hour" for my PC show nothing yet?** The value only appears once your PC has computed for at least one hour in this epoch. Before that the average would be too imprecise.

**Why did my solution count suddenly drop to 0?** A new epoch has started (every Wednesday at 12:00 UTC). Then everyone counts from zero again, including the network.

**Does "My computers" count here too?** No. The comparison shows only this PC. Other computers each count on their own.

**How do I update the app?** If **New version … ↗** appears on the left (or the **Download** button is shown under *Settings › Info*), click it. On the GitHub page download `…setup.exe` for Windows or `.deb` or `.AppImage` for Linux and install it over the old version. Settings, payout list and miner are preserved. Quit the app first via the icon next to the clock (*Quit*).

**I do not want the window to open at startup.** Untick *Show the window right away* under *Settings › How much and when* and save. The app still starts with the computer and computes, but only shows as an icon next to the clock.

**My computer is not supported?** The processor must support AVX2 (almost all computers from about 2013/2015 onwards). The app tells you this directly during setup. You can still finish the setup: this computer will not compute, but you can add other computers or servers under *My computers* and control them from here.

## Sharing out cores

Under *Settings › Recipients* you distribute the released cores (set under *How much and when*) among several recipients. Each recipient gets its own miner and **all compute simultaneously**. Even if your PC is only on for an hour, it computes for all of them during that hour.

- **At the top is the recipient you chose during setup** (usually yourself). They always get the remaining cores.
- **Up to 2 more recipients**, for example two projects, each with a fixed number of cores (at least 1). They keep their cores even if you release fewer cores under *How much and when*. You yourself then get fewer.
- **Support the developer AndyQus:** from 6 released cores on, 1 core computes for AndyQus, the developer of Qubic@home. A short note with thanks is shown directly below the row. You can give more cores or set it to 0. Below 6 cores it is off by default, but you can switch it on yourself. The developer's core is not taken away when you assign cores to projects: to give a project more, take cores from yourself or the other project. Below that it shows what percentage the developer's core currently makes up. This supports the work on Qubic@home, and all projects benefit: the app stays free, ad-free and keeps being developed.
- **Fewer than 6 cores released:** an automatically set developer core is removed. If you later release 6 or more cores again, the app asks when you save whether the developer should receive 1 core again (*Yes, 1 core* / *No*). If you set the developer's cores yourself, even to 0, it stays that way and the app does not ask.
- **Graphics card computes for:** a graphics card cannot be split. It computes for one of the chosen recipients until you change it here.

Example with 12 released cores: project A 2, project B 2, developer 1, leaving 7 cores for you.

On the home page *Split* shows the distribution and below it one line per miner: for whom, how many cores (or graphics card), whether it is computing or how long it has been in the queue, and its performance. In the log, each line ends with the miner it belongs to, e.g. `| CPU·YOU`, `| CPU·CORE` (the project's short code, at most five characters; which project has which code is shown on the server's web page under the *Projects* tab) or `| GPU·DEV` (developer). Lines with `[Qubic@home]` are written by the app; the rest come from the qli client.

**Why not percentages of computing time any more?** Previously a single miner switched between recipients. After every switch it had to rejoin the pool queue and often waited minutes to over an hour for work. With one miner per recipient there are no more switches. The app converts old percentage settings to cores on first start.

## Viewing and suggesting projects

The server's web page also has this world map under the *World map* tab. Both show everyone registered who has shared their country, even if they are not computing right now. Everyone registered without a team and without a country also appears as "Anonymous (symbolic)" at the Maldives. This is not their location. In the *Teams* tab, everyone without a team counts towards the group "Anonymous". To change this, enter a team or country in the app under *Settings › Team and map*. The **Registered devices** tile shows how many registrations there have been in total, even if a device is not computing right now. **Connected now** counts the devices on which the app is running (contact within the last 15 minutes). **Computing now** counts the devices that were computing in the last 5 minutes, even if they have not found a solution yet. Apps report this from version 0.0.5 on (0.0.5 itself only from the first reading, i.e. up to 25 minutes after the start); if only older ones are connected, "–" is shown.

Next to the heading of each tile at the top of the page there is an **ⓘ**. Hover over it or tap it for a short explanation of what the number means.

The web page refreshes by itself every 15 seconds while it is visible. When there is a new version of the page, it reloads itself.

The **Total performance** tile adds up the current it/s of all devices, and the *Teams* tab shows the performance per team. For this, once a minute the app reports to the Qubic@home server the current performance of your computer, whether it is computing right now, and which projects you support with which share. It does not break down how much you compute for yourself and for the developer. The web page shows only sums. The server neither stores nor shows names of people. If you are the only one in a team, however, its total is your performance; in that case, do not choose a team name that identifies you if you do not want that. The figures come from the apps themselves and never count as confirmed solutions. Devices with an older app version are not included.

An illustrated guide to downloading, installing and setting up (with pictures and short animations) is on the server's web page under the *Guide* tab: <https://qubic-at-home.qubic.tools/#guide>.

On the server's web page (the *Projects* tab next to *Teams*, in English and German) all projects you can compute for in the app are presented: name, short description, public Qubic ID and website. Each project also shows what is going on there right now: how many devices give it cores or the graphics card (*Registered devices*), on how many of them the app is running (*Connected now*), how many are computing for the project right now (*Computing now*) and their combined *Performance*. The figures come live from the apps; no confirmed solution is needed. If you compute for yourself and for projects, your device counts for each of these projects, but only with the part of its performance that computes for the project. Apps after version 0.0.6 report this. Until then a device only counts if you chose nothing but "For a project" during setup, and then with its entire performance. Only counts and sums, no names. If only one device supports a project, however, the sum is that device's performance. What the figures and the short codes in the app log mean is explained behind an ⓘ above the projects. If a project shows "Address to follow", it has been announced but is not yet selectable in the app.

You know a project that deserves support? Propose it via pull request in the repository. After a review it will be added.

## Multiple computers: PCs on your network and rented servers

Under *My computers* you manage further computers from one PC, as many as you like:

- **PC on your network:** another Windows or Linux PC at home or in the office running the Qubic@home app. You pair it with a code, without any passwords.
- **Rented Linux server:** a server in a data centre (e.g. Ubuntu without a screen). The app sets it up over SSH. It computes around the clock, even when your PC is off.

In both cases the new computer then computes for the same Qubic address as your PC (*Like this PC* checkbox). Each computer has its own name at the pool.

### Adding a PC on your network

On the **other PC** (the one to be controlled):

1. Install Qubic@home and open it.
   - If the app is new there, click **Set up from another PC** at the bottom of the *Who do you want to compute for?* step during setup.
   - If it is already set up, open *My computers* and click **Show pairing code** under *Let another PC control this one*.
2. The app shows the **computer name**, the **IP address** and a **pairing code** (for example `K7QM-4XPA-9TBR`). The code is valid for 10 minutes.
3. If Windows asks whether Qubic@home may communicate on the network, allow it for **private networks**.

On **your PC** (the one that controls):

1. Open *My computers*, click **+ Add computer** and choose **PC on my network**.
2. Enter the computer name (or IP address) and the code. The name in the list is freely chosen; if you leave it blank, the app uses the computer name.
3. Click **Pair**. The other PC appears in the list and now computes for the same Qubic address as your PC. If it was new, its setup is now complete.

Good to know:

- The other PC keeps its own behaviour (e.g. "Only when the PC is not in use"). You can change it in the detail view.
- It can only be controlled while it is on and the app is running there. The app starts with Windows for this (autostart).
- Only paired PCs may control it; the connection is encrypted and only possible from your own network. On the other PC under *Let another PC control this one* you can see which PCs are paired and **unpair** each one. Unticking there prevents any PC from controlling it.
- A PC can also be controlled by multiple PCs: just pair on each controlling PC with a new code each time.

### Adding a rented server

**Check first:** many server providers forbid crypto mining in their terms of service and will cancel the server otherwise. Read your provider's terms beforehand.

1. Open *My computers*, click **+ Add computer** and choose **Rented Linux server**.
2. Confirm that your provider allows mining.
3. Enter:
   - **Name:** freely chosen, e.g. "Miner 1".
   - **IP address** of the server (shown in your provider's customer panel).
   - **SSH user** (usually `root`) and **SSH port** (usually 22).
   - Login with **Password** or with **SSH key** (path to the key file, e.g. `~/.ssh/id_ed25519`). If you are not logging in as `root` and are using a key, also enter the **sudo password**.
4. Click **Connect**. The app shows the server fingerprint (`SHA256:…`). If you want to be sure, compare it with the information from your provider. Your password is only sent after you confirm.
5. Choose whether the app should open port 7451 in the server's firewall (recommended) and click **Install**.
6. The app shows each step. At the end the server computes for the same recipient as your PC.

Your passwords are **not saved**. They are used only for this one installation.

### What you see in "My computers"

- **At the top:** how many computers you have, how many are computing now, total performance and total cores.
- **List:** your PC and each additional computer with the *Like this PC* checkbox, address and type (*Network* or *Server*), state, cores, performance and recipient. If a server's *Recipients* setting differs from your PC, **≠ This PC** appears next to the recipient. Hovering over it, or clicking the server, shows what differs: recipient, split, developer core, Qubic@home server or "not set up".
- **Updating:** appears next to the state while a server is installing a new mining client.
- **Click on a computer:** opens its settings in a light blue panel below, so you don't confuse them with this PC's settings; **Close** hides the panel. At the top: *Name at pool*, state and Pause/Resume. Below that the same tabs as under *Settings*:
  - *How much and when*: number of cores, *Let the graphics card compute too* with the detected card (only on computers with a current app; rented servers always compute with the graphics card while the miner runs), "Always" or "On a schedule" (for PCs on the network also "Only when the PC is not in use").
  - *Recipients*: recipient, "Recipients like this PC", "Set up like this PC", cores for the developer. If you release 6 or more cores there, the app asks as it does for your PC.
  - *Info*: change name, mining client version with **Check now** (the computer fetches a new version immediately), miner log.
- **"Set up like this PC":** copies recipient, project cores, developer core and graphics card from your PC. The released cores and schedule of the server stay. If the server has fewer free cores, projects are trimmed from the end.
- **Apply schedule to all computers:** copies the schedule and developer core to all computers at once. Each computer's cores stay. Rented servers compute "Always" instead of "Only when the PC is not in use".
- **Remove from list:** this PC is unpaired on the computer. The computer keeps computing; press *Pause* first if it should stop.
- **Let another PC control this one:** below the list. Here you allow other PCs to control this PC, show the pairing code and unpair paired PCs.

### Applying "Recipients" to selected computers

In the list under *My computers* each computer has the **Like this PC** checkbox at the front. The same switch is also in the detail view ("Recipients like this PC"). The app treats PCs on the network and rented servers the same.

- **Checkbox ticked:** when you save under *Settings › Recipients*, this computer gets the same recipients, same split, same developer core and same graphics card choice as your PC. When you newly tick the checkbox, the computer is aligned immediately. A computer that is currently off is aligned as soon as the app reaches it again. This also applies when you switch recipients with *Change*.
- **Checkbox not ticked:** the computer keeps its own settings. If it differs from your PC, a grey **≠ This PC** appears in the list; that is intentional. Use *Set up like this PC* to align it once if needed.
- **Newly added computers** have the checkbox ticked. If you untick it, it stays unticked even after a reinstall.

Under *Settings › Recipients* it shows how many computers will receive the settings when you save; **Choose** leads to the list. After saving it shows how many computers were reached.

The checkbox does not copy cores or schedule – set those per computer. If you switch the recipient (e.g. from "for me" to a project), every computer with the checkbox is re-registered at the Qubic@home server. There it then counts as a new device. If you only change the split or the developer core, it stays the same device.

Other PCs with the app only receive updates if you have paired them by code (see above). Updates are sent only while the app is running on this PC.

### Payouts

Rewards go to your Qubic address, not to a specific computer. If your computers compute for the same address as your PC, you see all payouts once under *Payouts*.

### Directly on the server (for advanced users)

Via SSH on the server:

| Command | Effect |
| --- | --- |
| `qubic-at-home status` | Shows whether and for whom it is computing, and the mining client version |
| `qubic-at-home stop` / `start` | Switch computing off / on |
| `qubic-at-home threads 8` | Number of cores |
| `qubic-at-home gpu on` / `off` | Let the graphics card compute (shows the detected card) |
| `qubic-at-home unpair --all` | Unpair all PCs (no more control from the app after this) |

### Help with errors

| Message | What to do |
| --- | --- |
| No answer from server | Check IP address and SSH port. Is the server running? |
| Login failed | Check user and password or key |
| The server has a different SSH key | Aborted, no password sent. Was the server reinstalled recently? If not, do not proceed and contact your provider. |
| Please enter the sudo password | You are not logged in as `root`: enter the sudo password in the field below "SSH key" |
| Processor cannot do AVX2 | This server cannot compute |
| Installed but not reachable | In your provider's customer panel, open port **7451/TCP** in the firewall |
| Different certificate than at installation | If the server was reinstalled, remove it from the list and add it again. Otherwise do not connect. |
| Server and app have different versions | Add the server again (same IP). This updates it; settings are kept. |
| Clocks differ | Check the time on PC and server (enable automatic time) |
| Service is older and does not know "Check now" | Not a problem: the server still picks up new versions on its own, within an hour at the latest. To update, add the server again (same IP). |
| PC on network: not reachable | Is the other PC on and is the app running there (icon next to the clock)? Is *Let another PC control this one* switched on there? Is the network set to **Private** in Windows (Settings › Network and Internet)? Try the IP address the other PC shows instead of its computer name. |
| The other PC shows no valid code right now | There, choose **Show pairing code** or **New code**. A code is valid for 10 minutes and pairs exactly one PC. |
| The code is wrong | Try typing it again. The app corrects common mix-ups like O and 0 or I and 1. After 5 failed attempts a new code is needed. |
| The computer at this address does not know the code | The address belongs to a different device. Check the computer name or IP address. |
| Port 7451 is already in use on this PC | Another program (or the Qubic@home server service) is using the port. Close that program. |
| PC on network has a new IP address | Add the PC again with a new code; the checkbox and name are kept. Using the computer name instead of the IP address makes this less likely. |
| qli client … could not be installed | The current version keeps computing. The app tries again after 10 minutes; *Check now* tries immediately. If the error persists (e.g. "checksum mismatch"), notify the Qubic@home server operator. |

## Glossary

| Term | Meaning |
| --- | --- |
| Qubic address | Your public ID (60 capital letters). Rewards go here. Anyone may know it. |
| Token (qubic.li) | Personal access key to your qubic.li account (`accessToken`). Optional. Keep it secret. |
| Solution | A small neural network your miner found that makes fewer errors than its predecessor. The network accepts it. |
| Work points | Points at qubic.li for work done. The payout of an epoch is split by them. |
| Epoch | One week in the Qubic network, from Wednesday 12:00 UTC to the next Wednesday. After that all counters start again. |
| Seed | Your secret wallet key (55 lower-case letters). **Never** enter it anywhere. |
| SSH | Encrypted access to a server over the internet |
| Fingerprint | Short identifier by which you can confirm you are speaking to the right server |
| Port 7451 | The access point the app uses to control your server or other PC |
| Pairing code | One-time code (12 characters, valid 10 minutes) used to pair a PC on the network with your PC |
| Name at pool | Automatically assigned name under which a computer computes at the pool. Each computer has its own, even if all compute for the same Qubic address. |
