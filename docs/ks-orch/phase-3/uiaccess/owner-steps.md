# Owner steps: signing, installing and running the release daemon (uiAccess)

**Everything in this file is run by the owner, by hand.** The agents never create, import or change a certificate, never
sign a file, never install under Program Files, never run the daemon and never inject input (`CLAUDE.md` "Safety rules
for agents"; `<orch>/OWNER-DECISIONS.md`, 2026-12-06). The commands below are prepared here so they can be copied and
pasted; each one says what it does and how to confirm it worked.

**What is UNVERIFIED is written as an observation, never as an assumption.** The items marked "**observe**" below are
the ones the research could not settle (`<orch>/phase-3/uiaccess/research.md`, sections 1.2, 1.4 and 3): the exact
failure mode when a requirement is missing, the exact error when a uiAccess binary is started through `CreateProcess`,
whether the TrustedPublisher store is also needed, whether a uiAccess parent passes the flag to its children, and
whether the Task Scheduler needs administrator rights. Record what happens; do not assume.

**The facts behind the steps** (research.md, with the citations there):

- the uiAccess manifest must be `level="asInvoker" uiAccess="true"`; the binary must be **signed** with a certificate
  trusted by the **local machine** root store, and it must live in an admin-only directory on the system drive
  (Program Files);
- a **self-signed certificate imported into `Cert:\LocalMachine\Root` satisfies that check**: "signed by a code signing
  certificate that's trusted by the local machine root certificate store. There was no special requirement for the
  certificate outside of this, for example it doesn't need to have a special EKU or cross signing by Microsoft" (Project
  Zero, 2026-02-12). AutoHotkey ships exactly this route;
- for an **administrator** account the daemon then runs at **High integrity (0x3000)** with the caller's filtered
  (non-administrator) token and **no UAC prompt**; for a standard account it would run at Medium+0x10 and could not
  reach elevated windows. **The account must stay in the Administrators group**;
- the launch must go through the shell: "UIA.exe files cannot be started via CreateProcess due to security restrictions"
  (AutoHotkey docs).

**Placeholders** (set them once in the first PowerShell window; they are lost when the window closes):

| Placeholder | Value | Used in |
|---|---|---|
| `$Subject` | the certificate subject, e.g. `CN=key-switch-rs` | step 1 |
| `$Thumbprint` | the certificate's thumbprint (printed by step 1) | steps 2-4 |
| `$BuildDir` | the folder of the release build, e.g. `C:\projects\switch-rs\target\release` | step 3 |
| `$InstallDir` | `C:\Program Files\key-switch-rs` | step 5 |
| `$TimestampUrl` | an RFC 3161 timestamp server (see step 3) | step 3 |
| `$Signtool` | the full path of `signtool.exe` | steps 3-4 |

---

## Step 0 - the tools (once)

```powershell
# Locate signtool.exe (it ships with the Windows SDK). Nothing else is needed.
$SdkBin = Get-ChildItem 'C:\Program Files (x86)\Windows Kits\10\bin' -Directory -ErrorAction SilentlyContinue |
    Where-Object { Test-Path (Join-Path $_.FullName 'x64\signtool.exe') } |
    Sort-Object { try { [version]$_.Name } catch { [version]'0.0' } } -Descending |
    Select-Object -First 1
if (-not $SdkBin) { throw 'No Windows SDK found. Install the Windows SDK (Build Tools) and run this again.' }
$Signtool = Join-Path $SdkBin.FullName 'x64\signtool.exe'
& $Signtool /?
```

*What it does:* finds the newest Windows SDK and prints `signtool`'s help. **Confirm:** the help text appears (no
"not recognized" error). If the SDK is missing, install it once; everything else works without it.

---

## Step 1 - create the code-signing certificate

Run in a **normal** PowerShell window (no elevation needed: the certificate goes into the current user's personal
store, and the private key never has to leave the machine).

```powershell
$Subject = 'CN=key-switch-rs'
$Cert = New-SelfSignedCertificate `
    -Subject $Subject `
    -Type CodeSigningCert `
    -CertStoreLocation 'Cert:\CurrentUser\My' `
    -NotAfter (Get-Date).AddYears(10) `
    -KeyExportPolicy Exportable `
    -FriendlyName 'key-switch-rs uiAccess signing'
$Thumbprint = $Cert.Thumbprint
$Thumbprint
```

*What it does:* creates a **self-signed** certificate with the code-signing extended key usage
(1.3.6.1.5.7.3.3) and the `DigitalSignature` key usage - the same shape AutoHotkey uses. The EKU is **not** required
by the documented uiAccess check (Project Zero says no special EKU is needed); it is set because it matches the prior
art and costs nothing. The validity is ten years (owner decision, 2026-12-06), and every signature carries an RFC 3161
timestamp (step 3), so it stays valid after the certificate expires. The private key is exportable and is kept as one
password-protected .pfx (step 10).
**Confirm:** the command prints a 40-character hex thumbprint, and:

```powershell
Get-ChildItem Cert:\CurrentUser\My | Where-Object { $_.Thumbprint -eq $Thumbprint } |
    Format-List Subject, Thumbprint, NotAfter, HasPrivateKey
```

shows `HasPrivateKey : True` and the subject you chose.

*Fallback*, if your PowerShell rejects `-Type CodeSigningCert` (the exact `-Type` value names were not verified in the
research session) - this form is explicit about the EKU:

```powershell
$Cert = New-SelfSignedCertificate -Subject $Subject -Type Custom -KeyUsage DigitalSignature `
    -KeyAlgorithm RSA -KeyLength 3072 -KeyExportPolicy Exportable `
    -CertStoreLocation 'Cert:\CurrentUser\My' -NotAfter (Get-Date).AddYears(10) `
    -TextExtension @('2.5.29.37={text}1.3.6.1.5.7.3.3')
$Thumbprint = $Cert.Thumbprint
```

---

## Step 2 - trust the certificate on this machine

Run in an **elevated** PowerShell window ("Run as administrator"). The documented check is against the **local
machine** root store, so the **machine** store is what matters - a certificate imported only into
`Cert:\CurrentUser\Root` does not satisfy it.

```powershell
$CertFile = Join-Path $env:TEMP 'key-switch-rs.cer'
Export-Certificate -Cert "Cert:\CurrentUser\My\$Thumbprint" -FilePath $CertFile -Type CERT -Force
Import-Certificate -FilePath $CertFile -CertStoreLocation 'Cert:\LocalMachine\Root'
```

*What it does:* exports the public part of the certificate and imports it into the machine's **Trusted Root
Certification Authorities** store - the store the uiAccess requirement names and the store AutoHotkey writes to.
**Confirm:** Windows shows a warning dialog ("You are about to install a certificate from a certification authority
that is not trusted...") - **click Yes** - and then:

```powershell
Get-ChildItem Cert:\LocalMachine\Root | Where-Object { $_.Thumbprint -eq $Thumbprint } |
    Format-List Subject, Thumbprint, NotAfter
```

lists the certificate.

*If the daemon starts but without the UI Access flag* (see step 6, the log line), import the same file into the
machine's TrustedPublisher store as well and try again:

```powershell
Import-Certificate -FilePath $CertFile -CertStoreLocation 'Cert:\LocalMachine\TrustedPublisher'
```

**Observe:** no source names that store; it is only a documented fallback, so record whether it was needed.

---

## Step 3 - sign the release binaries

**Sign after the build and never modify a signed file afterwards** - a changed byte invalidates the signature
("UIA.exe files cannot be modified, as it would invalidate the file's digital signature", AutoHotkey docs). Run in a
normal PowerShell window, in the folder of the release build.

```powershell
$BuildDir    = 'C:\projects\switch-rs\target\release'
$TimestampUrl = 'http://timestamp.digicert.com'   # any RFC 3161 server; must be reachable from this machine
$SignedDaemon = Join-Path $BuildDir 'key-switch-rs.exe'
$SignedCli    = Join-Path $BuildDir 'swch.exe'

& $Signtool sign /fd SHA256 /tr $TimestampUrl /td SHA256 /sha1 $Thumbprint $SignedDaemon
& $Signtool sign /fd SHA256 /tr $TimestampUrl /td SHA256 /sha1 $Thumbprint $SignedCli
```

*What it does:* `signtool sign` writes an **Authenticode** signature over the file: `/fd SHA256` picks the SHA-256
digest (SHA-1 is distrusted by modern Windows for code signing), `/sha1` selects the certificate by thumbprint from
the **user** store (the certificate lives in `Cert:\CurrentUser\My`, so no `/sm` switch is needed - `/sm` would be for
a machine store, and its text was not verified in the research session), and `/tr`/`/td` add an RFC 3161 timestamp so
the signature stays valid even when the certificate expires. The daemon is the one that matters (it carries the
uiAccess manifest); the CLI is signed for one consistent trust story.
**Confirm:** each command ends with "Successfully signed file ...".

**The timestamp is required** (owner decision, 2026-12-06): do not sign without `/tr` and `/td`. If the server above is
not reachable from this machine, pick another RFC 3161 server - for example `http://timestamp.sectigo.com` or
`https://freetsa.org/tsr` - and sign again; a signature without a timestamp would die with the certificate.

*Which timestamp server*: the default is DigiCert's public RFC 3161 server; any reachable RFC 3161 server is fine.
**Observe** which one answered, and read the timestamp line of step 4's output to confirm it was applied.

---

## Step 4 - verify the signature and the manifest

```powershell
& $Signtool verify /pa /v $SignedDaemon
Get-AuthenticodeSignature $SignedDaemon | Format-List Status, StatusMessage, SignerCertificate
```

*What it does:* verifies the Authenticode signature against the machine's trust store (`/pa`) and prints the result
verbosely, and then reads the signature through the PowerShell cmdlet.
**Confirm:** "Successfully Verified" and `Status : Valid` with the signer certificate's subject `CN=key-switch-rs`.

**Also check that the uiAccess attribute survived the signing** (the manifest is embedded in the binary by the
linker, and the signature covers it):

```powershell
$Mt = Join-Path $SdkBin.FullName 'x64\mt.exe'
& $Mt -nologo -inputresource:"$SignedDaemon;#1" -out:"$env:TEMP\key-switch-rs.manifest.xml"
Select-String -Path "$env:TEMP\key-switch-rs.manifest.xml" -Pattern 'requestedExecutionLevel|uiAccess'
```

*Confirm:* one line with `<requestedExecutionLevel level="asInvoker" uiAccess="true"/>`. If `mt.exe` is missing, skip
this check - the same string is visible in the binary itself:

```powershell
Select-String -Path $SignedDaemon -Pattern 'uiAccess="true"' -Encoding unicode -SimpleMatch
```

---

## Step 5 - install under Program Files with the right ACL

Run in an **elevated** PowerShell window.

```powershell
$InstallDir = 'C:\Program Files\key-switch-rs'
New-Item -ItemType Directory -Path $InstallDir -Force | Out-Null
Copy-Item $SignedDaemon (Join-Path $InstallDir 'key-switch-rs.exe') -Force
Copy-Item $SignedCli    (Join-Path $InstallDir 'swch.exe') -Force

# The folder must be writable only by administrators. Drop the inherited ACEs and
# grant exactly: Administrators and SYSTEM full control, Users read and execute.
# The SIDs are used so the command works on a non-English Windows.
icacls $InstallDir /inheritance:r /grant:r '*S-1-5-32-544:(OI)(CI)F' '*S-1-5-18:(OI)(CI)F' '*S-1-5-32-545:(OI)(CI)RX'
icacls $InstallDir
```

*What it does:* creates the install folder, copies the **already signed** binaries into it (the copy must not change
the file - `Copy-Item` preserves the bytes), and then sets the folder's access control: the inherited entries are
removed (`/inheritance:r`) and only three explicit entries are granted (`/grant:r` replaces the named accounts' grants):
Administrators (`S-1-5-32-544`) and SYSTEM (`S-1-5-18`) with full control, Users (`S-1-5-32-545`) with read and
execute. The interactive user (an administrator) can read and run the files; a non-administrator cannot write them,
which is what the secure-location requirement asks for.
**Confirm:** the `icacls` listing shows three entries and no `Everyone:(...)(W)`; the interactive user's own account
still appears under `BUILTIN\Administrators` with `(F)`.

**Observe:** the exact ACL rule for a uiAccess binary is not spelled out word for word in the sources read. If the
daemon starts **without** the UI Access flag (step 6 shows a medium level), the folder is too permissive - tighten it
further and retry.

*Why both binaries:* `swch open` finds the daemon **next to `swch.exe`**
(`src/bin/swch.rs:97-102`), so the two files belong in the same folder.

---

## Step 6 - the first run and the decisive check

Run in a **normal** (not elevated) PowerShell window.

```powershell
& "$InstallDir\swch.exe" open
Start-Sleep -Seconds 2
Get-Content "$env:LOCALAPPDATA\key-switch-rs\daemon.log" -Tail 20
```

*What it does:* `swch open` starts the daemon through the shell (`ShellExecuteW` with the default verb - **not**
`CreateProcess` and **not** the "runas" verb, which would force a UAC prompt and an elevated daemon).
**Confirm:**

1. **no UAC prompt** appears;
2. the log shows the daemon's start line and the **integrity line** of the deployment lane
   (`p3-deploy-manifest`, item 6): the expected values for an administrator account are
   **integrity level 0x3000 (high)** and **not elevated**. A medium level (0x2000) means the file is unsigned or
   sits in a writable directory; "elevated" means the old `requireAdministrator` build is still in place;
3. the commands answer from this normal console:

```powershell
& "$InstallDir\swch.exe" status
& "$InstallDir\swch.exe" off
& "$InstallDir\swch.exe" on
```

**The decisive check (the hook must see keys typed into an elevated window).** Put this binding in the config (see
step 7):

```
( keys: "F13", action: Text("x") )
```

1. start Task Manager with "Run as administrator" (right-click the taskbar icon -> Run as administrator) and give it
   the focus;
2. press **F13** inside the elevated Task Manager window;
3. **expected:** an `x` appears in the window - the daemon typed into a high-integrity window;
4. **expected with a medium (debug) daemon:** nothing happens, because the hook does not see the key there
   (known issue 85). That difference is the proof that the deployment works.

The same check with `( keys: "F13", action: Launch(exe: "notepad.exe") )` works too: a Notepad window opens.

---

## Step 7 - the config

```powershell
$ConfigPath = Join-Path $env:APPDATA 'key-switch-rs\config.ron'
notepad $ConfigPath
```

*What it does:* opens the user's config in Notepad. After the config-location lane (roadmap 4.4) the daemon writes the
bundled template to `%APPDATA%\key-switch-rs\config.ron` on its first run and watches that file, so an edit saved
from a normal editor is picked up.
**Confirm:** the file exists after the first run, the daemon's log names it as the loaded config, and a saved edit
produces a reload line in the log within a second.

*Before the config-location lane lands*, the config sits **next to the executable**
(`C:\Program Files\key-switch-rs\config.ron`); a daemon that has no administrator rights cannot write it there and
the first run fails - that is exactly why roadmap 4.4 is pulled into Phase 3 (plan_revision, section 1.4).

---

## Step 8 - autostart

After the autostart lane (roadmap 4.5) the command `swch autostart enable` does this. Until then, the manual route:

**The task must start `swch.exe open`, not the daemon.** A uiAccess binary cannot be started through `CreateProcess`,
and the Task Scheduler creates its program directly - a task that ran the daemon would start it **without** the UI
Access flag, silently, and the symptom would be "the hook no longer sees elevated windows". The launcher needs a full
token, so the task runs at `RunLevel=HighestAvailable`; the daemon still gets no administrator rights.

Run in an **elevated** PowerShell window:

```powershell
$TaskXml = @"
<?xml version="1.0" encoding="UTF-16"?>
<Task version="1.2" xmlns="http://schemas.microsoft.com/windows/2004/02/mit/task">
  <RegistrationInfo>
    <Description>key-switch-rs (uiAccess)</Description>
  </RegistrationInfo>
  <Triggers>
    <LogonTrigger><Enabled>true</Enabled></LogonTrigger>
  </Triggers>
  <Settings>
    <MultipleInstancesPolicy>IgnoreNew</MultipleInstancesPolicy>
    <DisallowStartIfOnBatteries>false</DisallowStartIfOnBatteries>
    <StopIfGoingOnBatteries>false</StopIfGoingOnBatteries>
    <ExecutionTimeLimit>PT0S</ExecutionTimeLimit>
    <Priority>4</Priority>
  </Settings>
  <Principals>
    <Principal id="Author">
      <LogonType>InteractiveToken</LogonType>
      <RunLevel>HighestAvailable</RunLevel>
    </Principal>
  </Principals>
  <Actions Context="Author">
    <Exec>
      <Command>C:\Program Files\key-switch-rs\swch.exe</Command>
      <Arguments>open</Arguments>
    </Exec>
  </Actions>
</Task>
"@
$TaskXmlPath = Join-Path $env:TEMP 'key-switch-rs-task.xml'
[System.IO.File]::WriteAllText($TaskXmlPath, $TaskXml, [System.Text.Encoding]::Unicode)
schtasks /Create /TN 'key-switch-rs' /XML $TaskXmlPath /F
schtasks /Query /TN 'key-switch-rs' /V /FO LIST
```

*What it does:* writes the task definition in UTF-16 LE with a BOM (`schtasks /Create /XML` requires it) and creates a
logon task that runs `swch.exe open` at the highest available level.
**Confirm:** the query output lists the task, its `Task To Run` as `C:\Program Files\key-switch-rs\swch.exe open` and
its `Run As User` as the owner's account.

*To remove it:* `schtasks /Delete /TN 'key-switch-rs' /F`.

**Then:** sign out and sign in again. **Expected:** the daemon runs with **no UAC prompt and no window**, and its log
shows the same integrity line as step 6 (0x3000, not elevated). If the log says medium, the task started the daemon
without the flag - say so in the report; the lane's cut decides the fallback.

**Observe:** whether a *non-elevated* `swch` can create this task at all is not settled by the sources read. If the
`schtasks` command fails without elevation, create the task once in this elevated window (as above) and record that the
setup needs administrator rights.

---

## Step 9 - the observations (the UNVERIFIED items)

Each of these is something the owner **records**, not something the plan assumes. None of them blocks the deployment.

| # | Question | How to observe | What to record |
|---|---|---|---|
| O1 | What happens when a requirement is missing (unsigned file, or a file in a writable folder)? | copy the **unsigned** build to a temp folder and start it: `Copy-Item (Join-Path $BuildDir 'key-switch-rs.exe') "$env:TEMP\uiaccess-test.exe" -Force` (before it is signed) and then `& "$env:TEMP\uiaccess-test.exe"` | does it start? which integrity level? any dialog? which exit code? |
| O2 | The exact error when a uiAccess binary is started through `CreateProcess` | `Start-Process "$InstallDir\key-switch-rs.exe" -Wait -PassThru` (Start-Process uses CreateProcess) | the exact error text or exit code |
| O3 | Is the machine's TrustedPublisher store needed? | only if step 6 shows a medium level: import the .cer there (step 2) and retry | whether it changed the outcome |
| O4 | Does a `Launch` child inherit the UI Access flag? | bind `( keys: "F13", action: Launch(exe: "notepad.exe") )` and press F13 inside the elevated Task Manager; then have the child report its own level | whether a window opens, and the child's level |
| O5 | Does the Task Scheduler task need administrator rights? | run the `schtasks /Create` command of step 8 in a **normal** window | whether it succeeds |
| O6 | Does the timestamp survive a certificate expiry? | read the timestamp line of the `signtool verify /pa /v` output | the timestamp date and authority |

---

## Step 10 - the release artefacts and the key backup

**Key backup (once).** The private key can be lost; a lost key means a new certificate, a new root import and a
re-sign of every artefact:

```powershell
$Password = Read-Host -AsSecureString -Prompt 'Password for the key-switch-rs key backup'
Export-PfxCertificate -Cert "Cert:\CurrentUser\My\$Thumbprint" -FilePath "$env:USERPROFILE\key-switch-rs-signing.pfx" -Password $Password
```

Keep exactly **one** password-protected .pfx as the key backup (owner decision, 2026-12-06) and store it somewhere
safe - it is the key to everything this machine trusts. Do not leave extra copies of the key on the machine; the
password is typed only into the `Read-Host` prompt above and is never written into a script or a file.

**The release zip** (after the release lane): `scripts\release.ps1` stages the signed executables, `config.example.ron`,
README, LICENSE, CHANGELOG and `SHA256SUMS.txt` into a zip. It never signs and never installs:

```powershell
powershell -ExecutionPolicy Bypass -File C:\projects\switch-rs\scripts\release.ps1 `
    -InputDir C:\projects\switch-rs\target\release -OutputDir C:\projects\tmp\ks-release
```

**The release notes must say** that the artefacts are signed with a self-signed certificate that **only this machine
trusts** - another machine gets no SmartScreen reputation (plan_revision, section 1.7).

---

## Troubleshooting

| Symptom | Most likely cause | What to do |
|---|---|---|
| the daemon starts, the log says **medium** (0x2000) | the file is unsigned, or it is not in a secure location | re-check step 4 (the signature) and step 5 (the folder and its ACL) |
| the log says **high, elevated** | the old `requireAdministrator` build is still in place | rebuild with the deployment lane's `build.rs` and re-sign |
| `swch open` shows a **UAC prompt** | the CLI still uses the "runas" verb | the deployment lane has not landed yet |
| `ShellExecuteW failed (code ... )` | the shell refused to start the file | check the ACL and the certificate trust (steps 2 and 5) |
| the daemon does not start at all and the log is empty | the config could not be written next to the executable | the config-location lane has not landed yet (roadmap 4.4) |
| the task starts the daemon but the log says medium | the task runs the daemon binary directly | the task must run `swch.exe open` (step 8) |
| the elevated-window check does nothing | the daemon is at medium, or the binding is missing | check the integrity line and the config |
| `New-SelfSignedCertificate` is not found | the PKI module is missing | `Import-Module PKI`, or install the PKI module |
