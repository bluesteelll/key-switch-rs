# Research: uiAccess deployment for key-switch-rs

Brief: Phase 3, open question 3 (deployment: uiAccess="true" instead of requireAdministrator) · Date: 2026-12-06 · Repo commit: 7b107c0 (master) · Role: researcher (evidence only, no design)

## TL;DR

- A uiAccess daemon is **not** a medium-integrity daemon. For a user who is a member of the Administrators group, the UAC service gives the process **High integrity** with a copy of the caller's *filtered* (non-administrator) token: the same IL as today's elevated daemon, without administrator rights and **without a consent prompt** (Project Zero, 2026-02-12; Microsoft Learn, "Security Considerations for Assistive Technologies"). The two IL-based reasons for running elevated therefore disappear, and the privilege-based reason disappears with them.
- If the owner's Windows account is a **standard user**, uiAccess yields only Medium+0x10 (0x2010), which is still below High and therefore does **not** reach elevated windows (Learn UIAccess doc; Raymond Chen 2022-10-17). The owner's account must stay in the Administrators group for the deployment to solve the problem it exists for.
- **The pivotal question has a documented answer: yes, a self-signed certificate that the owner imports into the machine's store satisfies the uiAccess signature requirement.** Project Zero states the check is "signed by a code signing certificate that's trusted by the local machine root certificate store. There was no special requirement for the certificate outside of this, for example it doesn't need to have a special EKU or cross signing by Microsoft." AutoHotkey ships exactly that (a self-signed certificate named "AutoHotkey", code-signing EKU, expiry 9999, added to the machine's Root store) and signs its UIA copies with it. Store: `Cert:\LocalMachine\Root`. Publisher store: not named by any source read (UNVERIFIED whether it is needed; evidence says only the root store matters). Details and the exact owner steps are in section 4.
- The executable must live in an admin-only directory on the system drive (Program Files, Windows, System32, with documented exclusions). Under Program Files a standard user cannot write, so the config location and the log folder must move out of the install directory (roadmap item 4.4 is pulled into the deployment lane).
- The launch must go through the shell, not CreateProcess: "UIA.exe files cannot be started via CreateProcess due to security restrictions" (AutoHotkey docs). The repo's CLI starts the daemon with `ShellExecuteW` + the "runas" verb (`src/bin/swch.rs:105-135`), which today means *elevate*; under uiAccess it must be "open", so the UAC service applies the UI Access flag instead of elevating.
- Three things uiAccess does **not** give: administrator rights (HKLM writes, admin-only APIs), the secure desktop / SAS sequence / UAC consent UI (system IL), and the ability to install hooks *into* other processes.

## Question and interpretation

The brief asks for the documented facts of a uiAccess="true" deployment on Windows, for the architect of the Phase 3 deployment lane: the manifest form, the signature requirement, the secure locations, the integrity level and capabilities granted, child-process semantics, the self-signed route in detail (plus commercial, cloud and OSS alternatives), the developer workflow, and everything that changes for a low-level keyboard hook daemon. Interpretation: "uiAccess executable" means a desktop x64 PE with an embedded application manifest whose `requestedExecutionLevel` carries `uiAccess="true"`, installed under Program Files and signed with a certificate trusted by the machine's root store. "The owner" is a single Windows administrator who builds and runs key-switch-rs on his own machine; agents never sign, install, or run the daemon.

Everything below is fact-with-citation or explicitly marked UNVERIFIED. Inference is labelled as such. Where the evidence contradicts a premise in the brief or in the repository's own comments, that is called out in "Edge cases" and "Open questions".

## What the repo and book already establish

- The release daemon embeds a UAC fragment only, only for the MSVC release build of the daemon binary: `build.rs:27` (the `is_windows && profile == "release" && target_env == "msvc"` guard), `build.rs:32` (`/MANIFEST:EMBED`), `build.rs:34` (`/MANIFESTUAC:level='requireAdministrator' uiAccess='false'`). The `app.manifest` file in the repository root is **not** passed to the linker (`build.rs:1-12`): it is documentation only, and it says `uiAccess="false"` because "uiAccess="true" requires a signed binary installed under a protected directory" (`app.manifest:16-17`).
- `Cargo.toml` already carries the `[[bin]] name = "key-switch-rs" test = false bench = false` pair, with the reason spelled out: the manifest leaked into the libtest harness, and "running that harness fails with 'requires elevation' (os error 740) in a normal shell (KS-38)". Under uiAccess the same leak would be worse (a uiAccess harness would also need a signature and a secure location), so this rule must survive the change.
- The IPC pipe already carries a mandatory label that admits both daemon cases: `src/hook/ipc_server.rs:67-83`, `PIPE_SDDL` = `D:P(A;;GA;;;SY)(A;;GA;;;BA)(A;;GRGW;;;IU)S:(ML;;NWNR;;;ME)`. The comment says "medium and high are admitted". The code comments also encode the *current* assumption "(A;;GA;;;BA)" - "An elevated daemon creates every later pipe instance through this entry, whatever the logon type" (`src/hook/ipc_server.rs:74-77`) - which the deployment changes (see section 6).
- The foreground cache already queries other processes with the cross-IL-safe right: `src/platform/foreground.rs:29-30` and `:185-206` use `OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, ...)` + `QueryFullProcessImageNameW`.
- The CLI starts the daemon elevated today: `src/bin/swch.rs:105-135`, `ShellExecuteW` with the verb "runas".
- The `Launch` action uses CreateProcess, not the shell: `src/core/windows_actions.rs:352-358`, `std::process::Command::new(exe).args(args).spawn()`. `OpenUrl` uses `ShellExecuteW` with "open" (`src/core/windows_actions.rs:369-390`).
- The watchdog registers raw input and the control window registers session notifications: `src/hook/watchdog/mod.rs`, `src/hook/control_window.rs:36` and `:169` (`WTSRegisterSessionNotification`).
- Crate facts verified for the pinned versions: `Cargo.lock` pins `windows 0.62.2`, and the feature names the project uses (`Win32_UI_Input_KeyboardAndMouse`, `Win32_UI_WindowsAndMessaging`, `Win32_UI_Input`, `Win32_UI_Accessibility`, `Win32_System_Threading`, `Win32_System_RemoteDesktop`, `Win32_Security`) all exist in that release (docs.rs feature list for windows 0.62.2).

## 1. Requirements

### 1.1 The table of requirements

| # | Requirement | Enforced by | The rule, with the source | How key-switch-rs would satisfy it | Status |
|---|---|---|---|---|---|
| R1 | Embedded manifest with `uiAccess="true"` | the UAC service | "It must have an embedded manifest with the uiAccess attribute set to true." (Project Zero, 2026-02-12, quoting the Learn page) | same MSVC switch as today: `/MANIFESTUAC:level='asInvoker' uiAccess='true'` in `build.rs` | fact |
| R2 | The `level` attribute | - | Allowed values are `asInvoker`, `highestAvailable`, `requireAdministrator` (Application manifests, Learn). The Learn UIAccess example uses `level="highestAvailable" uiAccess="true"` and says "The value of the level attribute in this code is an example only." | `asInvoker` - no elevation, no prompt | fact |
| R3 | `requireAdministrator` together with `uiAccess="true"` | - | No Microsoft text read in this session forbids or defines the combination (the two attributes are described independently). UNVERIFIED | do not use it; it would request the consent prompt the deployment is meant to remove | UNVERIFIED |
| R4 | Signed with a certificate trusted by the machine's root store | the UAC service | "It must be signed by a code signing certificate that's trusted by the local machine root certificate store." (Project Zero) | self-signed certificate imported into `Cert:\LocalMachine\Root` | fact - see 1.2 |
| R5 | The signature check happens even if the policy is off | the OS | "Windows enforces a PKI signature check on any interactive application that requests running with a UIAccess integrity level, regardless of the state of this security setting." (UAC policy page, Learn) | as R4 | fact |
| R6 | Certificate type / EKU | - | "There was no special requirement for the certificate outside of this, for example it doesn't need to have a special EKU or cross signing by Microsoft." (Project Zero). AutoHotkey nevertheless sets the code-signing EKU (1.3.6.1.5.5.7.3.3) and KeyUsage DigitalSignature|DataEncipherment | set the code-signing EKU anyway (cheap, matches prior art) | fact + recommendation |
| R7 | Stored in an admin-only directory on the system drive | the UAC service | Program Files, the Windows directory (excluding some known writable locations), System32 (excluding some known writable locations) (Project Zero). The policy page lists: "\Program Files\ including subdirectories", "\Windows\system32\", "\Program Files (x86)\ including subdirectories for 64-bit versions of Windows" | install under `Program Files\key-switch-rs` | fact |
| R8 | The policy can relax R7, but not R4 | the "Only elevate UIAccess applications that are installed in secure locations" policy | When disabled: "An application can start with UIAccess integrity even if it doesn't reside in a secure location in the file system." (policy page) | keep the default; do not rely on policy edits | fact (do not change the owner's policy) |
| R9 | The process must be created by the shell, not by CreateProcess | the shell / UAC service | "UIA.exe files cannot be started via CreateProcess due to security restrictions." (AutoHotkey docs, "Run with UI Access") | `swch` starts the daemon with `ShellExecuteW` + "open" instead of "runas" | fact (prior art) |
| R10 | No consent prompt on start | the UAC service | "When a UI Access process is created through this RPC call it does not show the consent prompt unlike administrator elevation." (Project Zero) | `level="asInvoker"` + `uiAccess="true"` | fact |
| R11 | The caller's account must be an administrator for the elevated-window goal | IL rules | "An application that has UIAccess in the manifest and is launched by a user who is not in the administrators group, starts as 'medium+' IL and cannot access elevated UI" (Learn UIAccess doc) | the owner stays in Administrators | fact |
| R12 | The file must be signed **after** the manifest is final | the OS | AutoHotkey's own comment in the script that patches the manifest: "; Sign the file (otherwise uiAccess attribute is ignored)." (AutoHotkeyUX, `inc/EnableUIAccess.ahk`) | sign as the last release step | fact (prior art) |
| R13 | The signed file must not change afterwards | the signature | "UIA.exe files cannot be modified, as it would invalidate the file's digital signature." (AutoHotkey docs) | no post-sign patching; no in-place updates | fact (prior art) |
| R14 | A timestamp is not required, but is the documented recommendation | - | "Always time-stamp your Authenticode signatures. Without a time stamp, the signature becomes invalid when the signing certificate expires, and Windows will treat the binary as unsigned." (Learn, "Time Stamping Authenticode Signatures") | `/tr <RFC 3161 URL> /td SHA256`, or a very long certificate lifetime | fact |

### 1.2 The signature requirement in detail (the pivotal question)

**Answer: yes.** The evidence is sufficient to say that a self-signed certificate, created by the owner and imported into the certificate stores of his own machine, satisfies the uiAccess signature check. Three independent sources agree:

1. Project Zero (2026-02-12), describing the checks the UAC service imposes before it enables the UI Access flag: "It must be signed by a code signing certificate that's trusted by the local machine root certificate store. There was no special requirement for the certificate outside of this, for example it doesn't need to have a special EKU or cross signing by Microsoft."
2. The Learn UIAccess overview: "To use UIAccess, an assistive technology application needs to: Be signed using an Authenticode code signing certificate. Be trusted by the system. The application must be installed in a secure location that requires a user account control (UAC) prompt for access. For example, the Program Files folder. Be built with a manifest file that includes the uiAccess flag."
3. The prior art: AutoHotkey ships a self-signed "UI Access" build. Its installer script (`AutoHotkey/AutoHotkeyUX`, `inc/EnableUIAccess.ahk`, branch `main`) opens the **machine Root store** (`Crypt32\CertOpenStore` with `STORE_PROV_SYSTEM_W` and `SYSTEM_STORE_LOCAL_MACHINE` and the store name "Root"), looks for a certificate named "AutoHotkey" that has a private key, creates one if missing, patches `uiAccess="true"` into the embedded manifest of the executable and signs the file. The created certificate is self-signed with `CryptCreateSelfSignCertificate`, key usage DigitalSignature|DataEncipherment, EKU 1.3.6.1.5.5.7.3.3 (code signing), and an expiry of 9999-01-01, and is added to the Root store with `CertAddCertificateContextToStore`. The AutoHotkey docs describe the same procedure in prose: "Copies AutoHotkeyA32.exe, AutoHotkeyU32.exe and (if present) AutoHotkeyU64.exe to AutoHotkey*_UIA.exe. Sets the uiAccess attribute in each UIA file's embedded manifest. Creates a self-signed digital certificate named 'AutoHotkey' and signs each UIA file."

Which store and which properties:

| Aspect | What the evidence says | Status |
|---|---|---|
| Root store | the *local machine* root certificate store (Project Zero). AutoHotkey uses `Cert:\LocalMachine\Root`, i.e. "Trusted Root Certification Authorities", machine-wide | fact |
| TrustedPublisher store | not named by any source read in this session; the documented check is the root store only | UNVERIFIED whether it is needed (evidence says it is not) |
| EKU | not required (Project Zero); AutoHotkey sets code signing; the Learn timestamping page asks for SHA-256 digests | fact |
| Key usage | not required; AutoHotkey sets DigitalSignature|DataEncipherment | fact |
| Validity | no documented requirement; AutoHotkey uses 9999-01-01 to sidestep expiry; without a timestamp the signature dies with the certificate (Learn) | fact |
| Private key | must exist on the machine that signs; AutoHotkey generates it with `CryptGenKey(AT_SIGNATURE, EXPORTABLE)` | fact |
| Signature kind | Authenticode over the final file, after the manifest is final | fact |

**What the evidence does not settle:** the *exact* failure mode when a requirement is missing (R1, R4 or R7). Project Zero says the checks "gate" enabling the flag; the natural reading is that the process then starts **without** the UI Access flag (silently, as an ordinary process at the caller's IL), but no Microsoft text read in this session states the error, the exit code or the dialog. UNVERIFIED - probe 3 in section "Probes".

### 1.3 Secure locations

- Program Files (and subdirectories), `\Windows\system32\`, `\Program Files (x86)\` (subdirectories included, for 64-bit Windows) - the policy page's list.
- Project Zero's phrasing for the service-side check: "The Program Files directory / The Windows directory (excluding some known writable locations) / The System32 directory (excluding some known writable locations)" - i.e. the Windows and System32 lists are narrower than the policy page's list, which names only `\Windows\system32\`. Practical consequence for the architect: **use Program Files**; the other two lists differ between the two sources and are not worth relying on.
- "Relatively secure locations are limited to the following directories" (policy page). The directory must be writeable only by administrators.

### 1.4 Start behaviour

- **No UAC prompt from a non-elevated parent**: Project Zero - "When a UI Access process is created through this RPC call it does not show the consent prompt unlike administrator elevation. This is important as otherwise there was a risk that a user couldn't create the accessibility application needed by them to click the consent prompt for elevation."
- The process is created by a system service, not by the caller: "Enabling this flag through a call to NtSetInformationToken with the TokenUIAccess information class was gated behind a check for SE_TCB_NAME privilege, and so it couldn't be performed by a limited user. Therefore in order to create a UI Access capable process a system service was necessary to enable the flag and create the new process. UAC already needed a system service, so creating a UI Access process was made part of the same flow that was used for launching an administrator process through the RAiLaunchAdminProcess RPC call."
- Consequence: the launch must be routed through that service, i.e. through the shell - which matches AutoHotkey's "UIA.exe files cannot be started via CreateProcess due to security restrictions."
- If a requirement is missing: UNVERIFIED (see 1.2).

## 2. What it grants

### 2.1 The integrity level

Project Zero (2026-02-12) describes what the UAC service does once the checks pass: "the service will take a copy of the caller's access token, enable the UI Access flag and increase the integrity level as follows based on the caller: If the caller is a limited user of an UAC administrator it will set the integrity level to High. If the caller is an administrator then it will set the integrity level to High (normally a no-op). If the caller is a normal user, the integrity level is set to the caller's integrity plus 16 up to a maximum of High."

The Learn UIAccess page states the same in prose: "An application that doesn't have UIAccess in the manifest starts with medium IL and cannot access elevated ('medium+' IL) process UI. An application that has UIAccess in the manifest and is launched by a user who is not in the administrators group, starts as 'medium+' IL and cannot access elevated UI (nothing running as 'high' IL, such as apps launched through a Right click -> Run as administrator). An application has UI Access and is launched by an admin user starts as 'high' IL and can access elevated UI because it has the same IL."

Raymond Chen (2022-10-17) names the extra level: "There's also an unnamed integrity level that is SECURITY_MANDATORY_MEDIUM_RID + 0x10 which is assigned to medium integrity applications with UIAccess rights." (0x2010, "Medium+0x10"; distinct from `SECURITY_MANDATORY_MEDIUM_PLUS_RID`.)

| Caller (the user's Windows account) | IL of the uiAccess process | Token | Reaches elevated (High IL) windows? |
|---|---|---|---|
| Member of Administrators, running a non-elevated (filtered) shell | **High (0x3000)** | copy of the caller's **filtered** token: no admin privileges | yes - same IL as the target |
| Member of Administrators, running an elevated shell | High (no-op) | elevated admin token | yes |
| Standard user | Medium+0x10 (0x2010) | the user's standard token | **no** |

Consequence for the owner: the deployment works only if his account stays in the Administrators group. He already satisfies this - the daemon runs today with `requireAdministrator`.

### 2.2 What the flag does and does not change

| Capability | Today (requireAdministrator) | Under uiAccess (admin account) | Evidence |
|---|---|---|---|
| Integrity level | High | High (unchanged) | Project Zero; Learn UIAccess doc |
| Administrator privileges in the token | yes | **no** (filtered token copy) | Project Zero: "the service will take a copy of the caller's access token" |
| UAC consent prompt at start | yes | no | Project Zero |
| `WH_KEYBOARD_LL` receives keys typed into elevated windows | yes | yes - the hook's IL equals the target's IL | Project Zero: "if you have the same integrity level as the target process, the UI Access flag becomes irrelevant and you can directly compromise the process with at least one window by using windows hooks to inject a DLL"; the UIPI block below |
| `SendInput` into elevated windows | yes | yes | SendInput doc: "This function fails when it is blocked by UIPI. Note that neither GetLastError nor the return value will indicate the failure was caused by UIPI blocking."; manifest doc: `uiAccess` "bypass user interface protection levels and drive input to higher-permission windows on the desktop" |
| Posted messages into elevated windows | yes | yes | PostMessageW doc: "Starting with Windows Vista, message posting is subject to UIPI. The thread of a process can post messages only to message queues of threads in processes of lesser or equal integrity level."; Project Zero: the UI Access flag permits "sending window messages to other higher integrity processes" |
| Installing hooks *into* other processes (DLL injection into a target) | yes (admin) | **no** | Project Zero: "the UI Access flag only permits bypassing a limited set of operations such as sending window messages to other higher integrity processes. It doesn't permit using things like windows hooks which allow for code injection into a process." |
| `SetWinEventHook` (out-of-context) | works | expected unchanged - no integrity-level gate for out-of-context hooks was found in any source read | UNVERIFIED; probe 8 |
| Registry writes to HKLM, admin-only APIs | yes | **no** - High IL is not a privilege | MIC doc: MIC "is in addition to discretionary access control"; the DACL still denies |
| Reading other processes (`OpenProcess` + `QueryFullProcessImageNameW`) | yes | yes | `PROCESS_QUERY_LIMITED_INFORMATION` exists exactly for this (section 6) |
| The secure desktop, Ctrl+Alt+Del, the UAC consent UI | no | no | Learn UIAccess doc: "None of the previously listed scenarios provide access to UI running under the system IL. This is only possible if the process is launched in the user account control (UAC) desktop under SYSTEM (and system IL). In this case, setting UIAccess has no effect." |

The UIPI rule that matters most for the hook: "User Interface Privilege Isolation (UIPI) implements restrictions in the Windows subsystem that prevent lower-privilege applications from sending messages or installing hooks in higher-privilege processes" (policy page). Raymond Chen, 2012-12-13: "Because UI Access bypasses User Interface Privilege Isolation (UIPI) security measures. The more valuable the target, the more substantial the security measures. UI Access allows low-integrity programs to access and interact with the user interface of high-integrity programs."

Note the two mechanisms, which are easy to conflate:
1. **Equal IL** (the admin case): the UIPI comparison itself stops blocking, so a global low-level hook and posted messages work against a High-IL window. This is what the daemon needs, and it is why the deployment keeps the hook's behaviour.
2. **The UI Access flag** (bypasses the UIPI comparison for a limited set of operations): relevant to a *standard-user* UI Access process, which is at Medium+0x10 and still cannot act on High-IL windows.

### 2.3 A security trade-off the owner should see

Project Zero's analysis of the same mechanism notes the flip side: a High-IL UI Access process can act on any process at High IL on the same desktop, and "the UI Access flag only permits bypassing a limited set of operations". The daemon moves from "admin token at High IL" to "non-admin token at High IL": the integrity-based protection is unchanged, the privilege-based one is gone. That is the intended trade (the daemon no longer holds admin rights), but it should be stated in the deployment note rather than discovered later.

Freshness caveat: the same post describes the Windows 11 "Administrator Protection" feature and states that nine bypasses of it "have now all been fixed". The UI Access implementation it describes is the one being fixed, so **the behaviour on a current Windows 11 build may differ from the text quoted here** (the post is dated 2026-02-12; the fixes post-date it). Treat the IL table as the best available description and confirm it with probe 1.

## 3. Child processes

Facts:

- Token and IL inheritance: "The only exception is the relationship that exists between parent and child processes. Child processes inherit the user's access token from the parent process. Both the parent and child processes, however, must have the same integrity level." (UAC how it works). And: "Processes you start and objects you create receive your integrity level (medium or high) or low if the executable file's level is low" (Mandatory Integrity Control).
- The UI Access flag lives on the token: "The solution Microsoft chose was to allocate a flag for the access token of a process called UI Access. If the process' access token had this flag set when it initialized its connection to the Win32 subsystem, the process would be granted special permissions to bypass many of the restrictions imposed by UIPI."
- "the integrity level of the token is not changed if the caller already has the UI Access flag enabled" (Project Zero) - stated for the service-mediated launch path.

| Question | Answer | Evidence / status |
|---|---|---|
| Token of a child started by CreateProcess | a copy of the parent's token (so: the filtered, non-admin, UI-Access-flagged token) | UAC how it works; MIC doc |
| IL of a child | the parent's IL - **High** for the admin case | MIC doc, UAC how it works |
| Does the child keep the UI Access flag? | not documented for the CreateProcess path. The flag is set by the service on the token it creates; a plain CreateProcess child inherits the token, and the flag is part of it, but no source read states the outcome | UNVERIFIED - probe 5 |
| Can a launched program end up above medium integrity? | **yes**: High IL, inherited. It can never exceed the parent's IL, and it holds no administrator privileges | MIC doc + UAC how it works |
| Can a launched program be an administrator? | today yes (the daemon is elevated, so children are elevated). Under uiAccess **no** unless it asks for it | inference from the token rules; probe 5 |
| `ShellExecuteEx` with the "runas" verb from a uiAccess process | the verb is defined as "Launches an application as Administrator. User Account Control (UAC) will prompt the user for consent to run the application elevated or enter the credentials of an administrator account used to run the application." (Learn, Launch / shell verbs) - so the child is fully elevated (admin token, High IL) and the user sees the consent prompt | fact |
| Can a uiAccess binary be started with CreateProcess at all? | no: "UIA.exe files cannot be started via CreateProcess due to security restrictions." (AutoHotkey docs) | fact (prior art) |
| Does a uiAccess process need a policy to raise an elevation prompt? | The Learn navigation of the UAC policy section lists a policy named "User Account Control: Allow UIAccess applications to prompt for elevation". The page itself was not reachable in this session | title: fact; content: UNVERIFIED - probe 6 |

Two consequences for the project:

1. **`Launch` changes behaviour.** Today `src/core/windows_actions.rs:352-358` spawns children from an elevated daemon, so a launched program runs as administrator. Under uiAccess the child inherits the non-admin token: programs launched by key-switch-rs would no longer be elevated. The owner's 2026-10-25 decision ("`Launch(elevated: true)` shows a UAC prompt (`runas`)") fits this, and `elevated:` exists on `Launch` only.
2. **The daemon's own start path changes.** `swch open` today uses "runas" (`src/bin/swch.rs:105-135`), which produces an *elevated admin* process. Under uiAccess it must use the default "open" verb so that the shell routes the launch through the UAC service and the UI Access flag is applied (and no consent prompt appears). Using "runas" would silently give the owner an elevated daemon again - the old deployment under a new name.

## 4. The self-signed route in detail

### 4.1 The exact manual steps (the owner runs these; agents never do)

The order matters: certificate first, then manifest, then sign, then install, then launch.

1. **Create the certificate** (owner, elevated PowerShell). Two documented routes:
   - PowerShell `New-SelfSignedCertificate` (the cmdlet exists with the parameters `-Type`, `-KeyUsage`, `-CertStoreLocation`, `-NotAfter`, `-KeyExportPolicy`, `-KeyLength`, `-FriendlyName` - the parameter list was read on the Learn page; the exact `-Type` value names for code signing were **not** read in this session, so the command line below is a sketch the owner should confirm against the page).
   - The AutoHotkey route, which needs no cmdlet: `CryptAcquireContext` + `CryptGenKey(AT_SIGNATURE, EXPORTABLE)` + `CertCreateSelfSignCertificate` with a `CERT_KEY_USAGE_RESTRICTION_INFO` of DigitalSignature|DataEncipherment and a `CERT_ENHKEY_USAGE` of 1.3.6.1.5.5.7.3.3, expiry 9999-01-01, then `CertAddCertificateContextToStore` into the machine Root store. (Describe, do not copy: AutoHotkey is GPL.)
   Sketch of the cmdlet form (illustrative, not a design):
   // SKETCH: illustrates the cmdlet; the owner confirms the exact flags on the Learn page
   New-SelfSignedCertificate -Type CodeSigningCert -KeyUsage DigitalSignature `
     -CertStoreLocation Cert:\LocalMachine\My -NotAfter <far future> -KeyExportPolicy Exportable
2. **Trust it on this machine.** Import the *certificate* (not only a public key) into `Cert:\LocalMachine\Root` ("Trusted Root Certification Authorities") of the **local machine**. This is the store the requirement names: "trusted by the local machine root certificate store" (Project Zero) - and the store AutoHotkey writes to. Importing into the *CurrentUser* Root store is a plausible-looking mistake: the requirement is machine-wide, and the daemon will run in the user's session but the check is a machine-level trust decision. (The need for machine-wide vs per-user trust is not spelled out word-for-word in the sources read; AutoHotkey's implementation is machine-wide, so machine-wide is the evidenced route.)
3. **Patch the manifest**: keep the release build's `/MANIFESTUAC:level='asInvoker' uiAccess='true'` switch (`build.rs`), so the manifest is embedded at link time and no post-build resource editing is needed. (AutoHotkey cannot use the linker switch - it ships a prebuilt exe - so it patches the embedded manifest of a *copy* of the exe with `BeginUpdateResource`/`UpdateResource`/`EndUpdateResource` and then signs it. key-switch-rs owns its build, so the linker switch is the cleaner route.)
4. **Sign the binary** with `signtool` (from the Windows SDK):
   - `/fd SHA256` - "Specifies the file digest algorithm to use for creating file signatures. The default is SHA1." (SignTool doc), and "Digest algorithm | SHA-256 (`/fd SHA256`). SHA-1 signatures are deprecated and distrusted by modern Windows versions for code signing." (Learn, Time Stamping Authenticode Signatures).
   - Timestamp: `/tr <RFC 3161 URL> /td SHA256` - "Specifies the URL of the RFC 3161 time stamp server. If this option (or /t) is not present, the signed file will not be time stamped." and "Time stamp protocol | RFC 3161 (`/tr` flag with `/td SHA256`)" (Learn, Time Stamping). The Learn example is: `signtool sign /fd SHA256 /tr https://timestamp.example.com /td SHA256 /a MyApp.exe`.
   - Certificate selection: `/sha1 <thumbprint>` ("Specifies the SHA1 hash of the signing certificate"), or `/f <pfx> /p <password>`, or `/s <store> /n <subject>`; `/a` "Configures SignTool to automatically select the best signing certificate."
   - With a self-signed certificate stored in `Cert:\LocalMachine\My`, the signing command needs the machine store: `/sm` is the documented switch for the machine store (`/s` without it means the user store) - the `/sm` switch's text was **not** read in this session (UNVERIFIED), so the owner should confirm it on the SignTool page.
5. **Verify**: `signtool verify /pa /v key-switch-rs.exe`. (`/pa` is documented: "Configures SignTool to verify that the digital signature of each of the files specified by the FileName argument complies with the PnP device installation signing requirements"; `/v` prints the verbose result.)
6. **Install** into `C:\Program Files\key-switch-rs\` (admin-only), together with the CLI and the config, with the config in a location a standard user can write (roadmap item 4.4 - see the open questions).
7. **Launch** through the shell: from `swch` use `ShellExecuteW` with the default verb ("open"), not "runas", and not CreateProcess.

### 4.2 What breaks, and when

| Event | Consequence | Evidence |
|---|---|---|
| The certificate expires and the binary was not timestamped | "Without a time stamp, the signature becomes invalid when the signing certificate expires, and Windows will treat the binary as unsigned." The daemon would then start as an ordinary process at the caller's IL - it would still run, but without the uiAccess effects (and, for a standard user, at Medium+0x10) | Learn, Time Stamping Authenticode Signatures; inference about the effect follows from Project Zero's gating |
| The machine is reinstalled, or the binary is copied to another machine | the root certificate is gone, the signature no longer chains to a trusted root, and the uiAccess check fails | AutoHotkey docs: "UIA.exe files created on one computer cannot run on other computers without first installing the digital certificate which was used to sign them."; Project Zero (the check is against *the local machine* root store) |
| The private key is lost | the binary cannot be re-signed; a new certificate must be created and re-imported, and the binary re-signed | inference from Authenticode mechanics |
| The binary is rebuilt | the signature is gone; the release pipeline must sign after the final build | AutoHotkey docs: "UIA.exe files cannot be modified, as it would invalidate the file's digital signature." |
| The certificate is revoked | Project Zero (2012): the signature requirement "allows your application's ability to obtain UI Access to be revoked by revoking the certificate" | fact for a CA-issued cert; for a self-signed one, revocation means removing it from the Root store |
| SmartScreen | the certificate is not publicly trusted and carries no reputation, so a *downloaded* binary may show the "Windows protected your PC" warning. The SmartScreen page documents the reputation mechanism but does not state this exact consequence for self-signed certificates | fact (mechanism) + inference (consequence) |

### 4.3 The alternatives, ranked by the evidence

| Route | Evidence | Cost | Effect on the uiAccess check | Notes |
|---|---|---|---|---|
| **Self-signed in the machine Root store** | Project Zero (the check is satisfied by any certificate trusted by the machine root store, no special EKU); AutoHotkey's shipped implementation | free, owner-time only | satisfied, on this machine only | the owner's chosen route; per-machine, breaks on reinstall |
| **Microsoft Artifact Signing (formerly Trusted Signing), Public Trust** | Learn overview: "Supports Public Trust, Private Trust, ..."; pricing: "Basic Plan: $9.99/month for up to 5,000 signatures; $0.005 per additional signature. Premium Plan: $99.99/month for up to 100,000 signatures"; eligibility: "Public Trust certificates are available to organizations in the United States, Canada, the European Union, the United Kingdom, Australia, New Zealand, Japan, South Korea, Singapore, Switzerland, Norway, and Israel. Individual developers must be located in the United States or Canada."; identity validation only in the Azure portal | $9.99/month | satisfied everywhere the chain is trusted; no local root import needed | **if the owner is outside the listed countries, Public Trust is not available to him** - then only Private Trust, which still needs the root trusted locally |
| **Microsoft Artifact Signing, Private Trust** | same overview | same | satisfied only after the private root is installed in the machine root store - i.e. the same work as the self-signed route, with the key held in Azure | a middle path: no local private key, but the same trust installation |
| **Commercial OV certificate** | a vendor price comparison (secondary source, prices verified 2026-11-10): "SSL.com OV Code Signing was the cheapest certificate at $129.00 ... Sectigo ($345.00) and DigiCert ($438.24)" | $129-$438 per year | satisfied; publicly trusted | public trust also buys SmartScreen reputation over time; exposes the owner's legal name; renewal each year |
| **SignPath Foundation (free for open source)** | the application URL is signpath.org/open-source; a community issue reports applying and being declined for lack of external traction | free if approved | satisfied (publicly trusted EV certificate for approved OSS) | the program page was **not readable** in this session; approval criteria and the certificate's trust chain are UNVERIFIED; an EV certificate is not required by the uiAccess check |

## 5. Developer workflow

Facts from the repository:

- The manifest is already scoped to one binary and one profile: `build.rs:27` gates on release + MSVC, and the linker arguments are scoped with `cargo:rustc-link-arg-bin=key-switch-rs=...` so `swch` never gets them. The same mechanism carries the new fragment: `/MANIFESTUAC:level='asInvoker' uiAccess='true'`. Nothing in the toolchain changes; only the switch value does.
- Debug builds embed nothing (`build.rs:37-42` warns when the toolchain is not MSVC; the unit test `debug_builds_embed_nothing_and_do_not_warn` pins it), so a debug run stays a plain medium-IL process with no signature requirement and no secure-location requirement.
- The `[[bin]] test = false bench = false` pair in `Cargo.toml` (KS-38) exists because "build.rs links the daemon with a requireAdministrator manifest, and that harness would inherit it and fail with 'requires elevation' (os error 740)". Under uiAccess the same inheritance would produce a harness that cannot start at all without a signature and Program Files. **The rule must stay**, and the reason in the comment should be updated.
- `app.manifest` is not passed to the linker at all (`build.rs:1-12`). Two ways to keep "one manifest for development and one for release" are already available: (a) the linker-switch approach, which is per-profile by construction (the recommended route, since the switch is already there); or (b) a full manifest file per configuration passed with `/MANIFESTINPUT`. Option (a) needs no new file.
- Signing cannot be a cargo step (the private key lives on the owner's machine, and agents never sign): the release becomes "build, then sign, then install". The build.rs helper is already a pure function of (is_windows, target_env, profile) with unit tests (`build.rs:17-45`), so the profile gating is testable without a build.
- The CLI stays a plain medium-IL process. It must, because it is the client of a pipe whose mandatory label admits medium clients (`src/hook/ipc_server.rs:79-82`).

How AutoHotkey does it (prior art, the closest thing in the wild):

- It ships **two shapes of the same program**: the ordinary `AutoHotkey.exe` (no manifest change, unsigned) and a `*_UIA.exe` copy (manifest patched to `uiAccess="true"`, signed). The user gets the UI Access variant only through an explicit opt-in ("Run with UI Access" context-menu entry, `/uiAccess` installer switch).
- The installed location is Program Files by default, "as the UI Access option requires the program to be installed under Program Files" (AutoHotkey v2 docs, "Using the Program").
- The self-signed certificate is created by the installer on the user's machine and reused if it exists (the script searches the Root store for a certificate named "AutoHotkey" with a private key and only creates one when none is found).
- The documented limits of the prior art: "UIA is only effective if the file is in a trusted location; i.e. a Program Files sub-directory"; "UIA.exe files created on one computer cannot run on other computers without first installing the digital certificate which was used to sign them"; "UIA.exe files cannot be started via CreateProcess due to security restrictions"; "UIA.exe files cannot be modified, as it would invalidate the file's digital signature"; "Because UIA programs run at a different 'integrity level' than other programs, they can only access objects registered by other UIA programs."
- The v2 script is `AutoHotkey/AutoHotkeyUX`, `inc/EnableUIAccess.ahk` (branch `main`); the v2 installer entry points are `install.ahk` and `ui-setup.ahk` in the same repository.

Design note the architect will need: a *signed* binary is not reproducible from a plain build alone, so "the release build" becomes a two-step artefact. AutoHotkey's answer - a separate signed copy with a different file name - keeps the development path and the shipping path separate and lets the unsigned binary stay the one used by the test suite. The alternative (one file name, signed in place) makes every local release build require the owner's signing key.

## 6. What changes for a low-level hook daemon

1. **The hook's integrity level does not change (admin case): High before, High after.** The rule that decides whether a global low-level hook sees a key event is the IL comparison between the hook's process and the target window's process, and the target of an elevated window is High IL. At equal IL, hooks are permitted: "if you have the same integrity level as the target process, the UI Access flag becomes irrelevant and you can directly compromise the process with at least one window by using windows hooks to inject a DLL" (Project Zero). The repository's own comment in `app.manifest:11-15` ("WH_KEYBOARD_LL installed from a medium-integrity process is blocked by UIPI from observing keystrokes delivered to higher-integrity windows") stays true for a *medium* process, and the deployment keeps the daemon out of that class.
2. **The hook's callback contract is untouched.** `LowLevelKeyboardProc`: "This hook is called in the context of the thread that installed it. The call is made by sending a message to the thread that installed the hook. Therefore, the thread that installed the hook must have a message loop." and "the WH_KEYBOARD_LL hook is not injected into another process. Instead, the context switches back to the process that installed the hook and it is called in its original context." The latency budget is unchanged: "The hook procedure should process a message in less time than the data entry specified in the LowLevelHooksTimeout value in the following registry key: HKEY_CURRENT_USER\Control Panel\Desktop. The value is in milliseconds ... Windows 10 version 1709 and later: The maximum timeout value the system allows is 1000 milliseconds (1 second) ... on Windows 7 and later, the hook is silently removed without being called. There is no way for the application to know whether the hook is removed." (the silent-removal behaviour is what the existing watchdog exists for).
3. **Raw input with `RIDEV_INPUTSINK` (the watchdog's health channel): unchanged.** "RIDEV_INPUTSINK 0x00000100 | If set, this enables the caller to receive the input even when the caller is not in the foreground. Note that hwndTarget must be specified." Raw input is per-desktop, so it does not see the secure desktop either - same as today.
4. **The foreground WinEvent hook: expected unchanged, no documented IL gate.** No source read in this session states an integrity-level restriction on out-of-context `SetWinEventHook` delivery. The daemon stays at High IL, so the present behaviour should be preserved - confirm with probe 8.
5. **`OpenProcess` + `QueryFullProcessImageNameW` against an elevated foreground process: works, and it already does.** "PROCESS_QUERY_LIMITED_INFORMATION (0x1000) | Required to retrieve certain information about a process (see GetExitCodeProcess, GetPriorityClass, IsProcessInJob, QueryFullProcessImageName) ... The PROCESS_QUERY_LIMITED_INFORMATION right was introduced to provide access to a subset of the information available through PROCESS_QUERY_INFORMATION." (Process Security and Access Rights). The repo already uses exactly this right (`src/platform/foreground.rs:185-206`), so the foreground cache keeps working whether the daemon is elevated or uiAccess.
6. **`WTSRegisterSessionNotification` (the control window): no IL requirement found** (UNVERIFIED); the control window is an ordinary top-level window on the interactive desktop (`src/hook/control_window.rs:169`), so nothing changes.
7. **The named pipe: the DACL comments in the code are now wrong.** The pipe's SDDL is `D:P(A;;GA;;;SY)(A;;GA;;;BA)(A;;GRGW;;;IU)S:(ML;;NWNR;;;ME)` (`src/hook/ipc_server.rs:67-83`). The mandatory label admits medium and high, so a uiAccess daemon at High IL (or at Medium+0x10 for a standard user) is admitted, and a medium `swch` is admitted - the pipe keeps working. But the code's rationale for the `(A;;GA;;;BA)` entry, "An elevated daemon creates every later pipe instance through this entry, whatever the logon type", is specific to the *elevated* daemon; under uiAccess the daemon creates later instances through the `(A;;GRGW;;;IU)` entry ("a daemon started from a normal console creates its later instances through this entry"), which the comment already anticipates. The architect must re-check the comment and the DACL against the new launch path. The Learn rule the DACL implements: "the system performs an access check before returning the handle. The access check compares the thread's access token and the requested access rights against the DACL in the named pipe's security descriptor."
8. **What the deployment actually removes: administrator rights.** Any daemon behaviour that needed them breaks. In the current tree the registry access is read-only (`src/system/registry.rs`), so nothing in the hook path needs admin rights - but the *install* path does (Program Files), and the config/log locations do (a standard user cannot write under Program Files).
9. **What the deployment adds to the release process:** a signing step after the build, a machine-root certificate installation, an install location under Program Files, and a start path through the shell.
10. **What the deployment changes in the CLI:** "runas" becomes "open" for the daemon start (`src/bin/swch.rs:105-135`), and the error message "user may have declined the UAC prompt" no longer applies to the daemon start.

## Comparison

| Aspect | requireAdministrator (today) | uiAccess="true" (self-signed, admin account) | uiAccess="true" (self-signed, standard user) |
|---|---|---|---|
| IL | High | High | Medium+0x10 |
| Token | elevated admin | filtered non-admin | standard |
| Start prompt | UAC consent | none | none |
| Sees keys in elevated windows | yes | yes | **no** |
| `SendInput` into elevated windows | yes | yes | no (IL below High) |
| Posted messages into elevated windows | yes | yes | no |
| Writes HKLM / admin APIs | yes | no | no |
| Install location | anywhere | Program Files (or the other secure list) | Program Files |
| Signature | none needed | required, machine-root trusted | required, machine-root trusted |
| Start path | any (CreateProcess fine) | shell (ShellExecute), not CreateProcess | shell |
| Children | elevated | non-admin, High IL | standard, Medium+0x10 |
| Effort | none | certificate + signing step + install + launch change | same |

## Edge cases

- **Re-entrancy and the injected-event sentinel:** unchanged. The sentinel in `dwExtraInfo` (`src/core/constants.rs`) and the `LLKHF_INJECTED` flag (`src/bench.rs:388`) do not interact with the deployment: the daemon's own `SendInput` re-enters its own hook exactly as before.
- **UIPI blocking of `SendInput` is silent.** "This function fails when it is blocked by UIPI. Note that neither GetLastError nor the return value will indicate the failure was caused by UIPI blocking." (SendInput doc). The repo already counts short `SendInput` batches (`src/logging/counters.rs:24-26`); under uiAccess with an admin account the blocking case disappears, so a counter that used to fire will go quiet - a behaviour change to expect in the logs, not a defect.
- **Secure desktop and SAS remain out of reach** (`2.2). A `WH_KEYBOARD_LL` hook is per-desktop, so keys typed on the UAC consent dialog are not delivered either way; the daemon must not be expected to remap them.
- **Fast user switching / sessions:** `WTSRegisterSessionNotification` is the daemon's session-change channel; no IL constraint was found, but the *secure desktop switch* still stops hook delivery, and the repo's existing resync/hiding-count logic (`src/engine/resync.rs`) is what covers it. Unchanged by the deployment.
- **Config and log locations.** Under Program Files a standard user cannot write; the daemon's config path and log folder must move to a per-user writable location. This is roadmap item 4.4 and it is pulled into the deployment lane by this decision. (The impact mapping is the project-analyst's deliverable, not this report's.)
- **Elevation state after the change.** `src/hook/installer.rs` is the only place hooks are installed, and it is compiled out under test; the deployment does not touch it. But the *watchdog* reinstalls hooks on the main thread if it suspects removal (`src/hook/health.rs`) - if the daemon is ever started without its uiAccess manifest (a mis-built binary, a missing certificate), the daemon still runs, silently at the wrong IL, and the symptom is "it no longer sees keys in elevated windows". No existing check would notice this; a start-up self-check of the process IL is a candidate (the architect's call, not a decision made here).
- **The `Launch` action's token change** (`3) is the one user-visible behaviour change that the deployment introduces silently.
- **The certificate's lifetime vs the binary's lifetime.** A long-lived (9999) self-signed certificate avoids the expiry cliff entirely and needs no timestamp, but it is a permanent machine-wide trust anchor - the owner should decide whether he wants that, or a 1-3 year certificate plus an RFC 3161 timestamp.
- **The signing key's custody.** If the key lives only on the owner's machine, CI cannot sign releases; the release process becomes owner-driven. A certificate whose private key is exportable (AutoHotkey's `EXPORTABLE`) allows a backup but also widens exposure.
- **Windows 11 "Administrator Protection".** Project Zero (2026-02-12) documents that a UI Access process can cross the new boundary and that nine bypasses were fixed afterwards. Whether that feature is enabled on the owner's machine is unknown, and the post-fix behaviour may differ from the text quoted in section 2 - freshness caveat, probe 1.

## Fit with the engine core

None of this touches `src/engine`, which stays pure (`#![forbid(unsafe_code)]`, no Win32 calls, no clock, no locks). Every item above lives at the build and Win32 edge: the linker switch in `build.rs`, the start verb in `src/bin/swch.rs`, the spawn semantics in `src/core/windows_actions.rs`, the pipe's SDDL in `src/hook/ipc_server.rs`, and the install layout. No decision logic, no matching rule and no gesture timing changes. The only pure-logic consequence is the `Launch` token semantics, which is a property of the OS, not of the engine.

## Probes for a human

Each is a manual check the owner performs; in the repo each maps to `#[ignore = "manual: ..."]` and must never be run by an agent.

1. **IL of the uiAccess daemon.** Build a release candidate with `level='asInvoker' uiAccess='true'`, sign it, install it under Program Files, and launch it from a *non-elevated* admin shell via `ShellExecuteW`("open"). Have the daemon print `GetTokenInformation(TokenIntegrityLevel)` and `TokenElevation` at start. Expect IL 0x3000 and TokenElevation = 0 for an admin account; 0x2010 for a standard-user account. Compare with the debug build (0x2000).
2. **The decisive check - elevated-window visibility.** With the uiAccess daemon running, type into an elevated window (for example `regedit` started with "Run as administrator") and watch the daemon's key-event counter. Repeat with the debug (medium-IL) daemon. Expected: events with uiAccess, none without. This is the acceptance test for the whole deployment.
3. **Failure modes.** (a) Launch the *unsigned* release binary from a temp directory. (b) Launch the *signed* binary from a temp directory. Record for each: does it start, does it start at IL 0x2010/0x2000, is there a dialog, what is the exit code. This pins the UNVERIFIED item in section 1.2.
4. **Start path.** From the daemon, try to start the uiAccess binary with `CreateProcess` and with `ShellExecuteEx`("open"); record the exact error for CreateProcess and the outcome for the shell.
5. **Child token.** From the uiAccess daemon, spawn a child (`std::process::Command`) and have it print its own IL and `TokenElevation`. Expect High IL and not elevated - the behavioural change in section 3.
6. **"runas" from a uiAccess process.** Call `ShellExecuteEx` with the "runas" verb from the uiAccess daemon and record whether the consent prompt appears and whether the child is elevated. This is the owner's `Launch(elevated: true)` requirement; also check whether the "Allow UIAccess applications to prompt for elevation" policy is needed.
7. **Pipe.** With the uiAccess daemon running, run `swch status` and `swch off` from a medium shell; confirm the pipe opens (the `IU` DACL entry plus the `ME` mandatory label path).
8. **Foreground cache.** Switch focus to an elevated window and confirm the daemon's foreground cache updates (the `EVENT_SYSTEM_FOREGROUND` WinEvent hook and the `PROCESS_QUERY_LIMITED_INFORMATION` query path).
9. **Signing hygiene.** Re-sign the binary after a rebuild and confirm `signtool verify /pa /v` succeeds; then modify one byte and confirm the verification fails (the "cannot be modified" rule).

## Open questions for the architect and the owner

Owner decisions (values and scope only):

1. **Does the owner stay in the Administrators group?** The deployment only solves the elevated-window problem if yes (section 2.1). Evidence-based default: yes, unchanged.
2. **Where does the daemon live?** `C:\Program Files\key-switch-rs\` (per-machine, admin-only, matches the secure-location requirement) versus a per-user install under Program Files (needs admin rights to write once). Affects autostart (item 4.5) and the config/log locations (item 4.4).
3. **Where does `config.ron` live under a per-machine install?** A standard user cannot write under Program Files, so either the config moves to a per-user location (and the owner edits it there) or the daemon gains a write capability it should not have.
4. **Certificate lifetime policy:** 9999-01-01, no timestamp (AutoHotkey style) versus 1-3 years plus an RFC 3161 timestamp (Microsoft's recommendation). The first needs no external service; the second needs a timestamp URL.
5. **Who signs, and where:** the owner's machine only (the key never leaves it, releases are owner-driven) or in CI (the key must then be exportable and stored in CI secrets). The self-signed route pushes towards the first.
6. **Is a fallback "run as administrator" mode kept?** Two deployment modes (uiAccess and requireAdministrator) mean two binaries and two manifests; the owner's 2026-10-25 decision assumes one deployment.
7. **Does `Launch(elevated: true)` need the "Allow UIAccess applications to prompt for elevation" policy?** Unresolved (probe 6), and it changes what the owner must configure.

Architect questions (the evidence is in hand, the choice is the architect's):

8. **One signed artefact or two?** Sign the release binary in place, or ship a signed copy next to an unsigned development binary (AutoHotkey's model). This drives the release script and the test-binary story (KS-38).
9. **Where does the manifest live?** Keep the linker switch (`build.rs`) or start passing a manifest file (`/MANIFESTINPUT`) and keep two variants. `app.manifest` is currently documentation only and would become either the shipped file or dead weight.
10. **Should the daemon verify its own IL at start?** A silently non-uiAccess daemon looks like "the hook broke". A one-line start-up check would turn a silent misconfiguration into a visible one - but it adds a Win32 call on the start path (not the hook path) and a new failure mode to log.
11. **Does the `Launch` token change need a config-visible note?** Children stop being elevated; an existing binding that launches an admin tool will need `elevated: true`.
12. **Does the DACL of the pipe change?** The comments in `src/hook/ipc_server.rs:74-77` encode the elevated-daemon assumption; the SDDL itself still admits the new daemon, but the rationale must be re-derived.

## Sources

Primary, Microsoft Learn (read 2026-12-06):

1. Application manifests - https://learn.microsoft.com/en-us/windows/win32/sbscs/application-manifests - the `level` values and the `uiAccess` attribute ("Set this value to true if you want the application to bypass user interface protection levels and drive input to higher-permission windows on the desktop ... Defaults to false. Additional restrictions from security policy settings may be applied, see User Account Control: Only elevate UIAccess applications that are installed in secure locations"). Read as the repository's raw Markdown (MicrosoftDocs/win32, `docs/desktop-src/SbsCs/application-manifests.md`).
2. Security Considerations for Assistive Technologies - https://learn.microsoft.com/en-us/windows/win32/winauto/uiauto-securityoverview - the UI Access requirements, the three IL cases, "None of the previously listed scenarios provide access to UI running under the system IL", the example manifest with `level="highestAvailable" uiAccess="true"` ("The value of the level attribute in this code is an example only"), and the page's `ms.date` 02/18/2026.
3. User Account Control: Only elevate UIAccess applications that are installed in secure locations - https://learn.microsoft.com/en-us/previous-versions/windows/it-pro/windows-10/security/threat-protection/security-policy-settings/user-account-control-only-elevate-uiaccess-applications-that-are-installed-in-secure-locations - the secure-location list, "Windows enforces a PKI signature check on any interactive application that requests running with a UIAccess integrity level, regardless of the state of this security setting", the UIPI background, the policy values.
4. Mandatory Integrity Control mechanism - https://learn.microsoft.com/en-us/windows/win32/secauthz/mandatory-integrity-control - "Windows defines four integrity levels: low, medium, high, and system ... Processes you start and objects you create receive your integrity level".
5. User Account Control: how it works - https://learn.microsoft.com/en-us/windows/security/application-security/application-control/user-account-control/how-it-works - "Child processes inherit the user's access token from the parent process. Both the parent and child processes, however, must have the same integrity level."
6. LowLevelKeyboardProc - https://learn.microsoft.com/en-us/windows/win32/winmsg/lowlevelkeyboardproc - the callback contract, the `LowLevelHooksTimeout` budget (HKEY_CURRENT_USER\Control Panel\Desktop, max 1000 ms on Windows 10 1709+, silent removal on Windows 7+).
7. SetWindowsHookExW - https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-setwindowshookexw - the `WH_KEYBOARD_LL` hook type and the "events are associated either with a specific thread or with all threads in the same desktop as the calling thread" rule.
8. SendInput - https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-sendinput - "This function fails when it is blocked by UIPI. Note that neither GetLastError nor the return value will indicate the failure was caused by UIPI blocking."
9. PostMessageW - https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-postmessagew - "message posting is subject to UIPI. The thread of a process can post messages only to message queues of threads in processes of lesser or equal integrity level."
10. RAWINPUTDEVICE - https://learn.microsoft.com/en-us/windows/win32/api/winuser/ns-winuser-rawinputdevice - `RIDEV_INPUTSINK`.
11. Process Security and Access Rights - https://learn.microsoft.com/en-us/windows/win32/procthread/process-security-and-access-rights - `PROCESS_QUERY_LIMITED_INFORMATION`.
12. Named Pipe Security and Access Rights - https://learn.microsoft.com/en-us/windows/win32/ipc/named-pipe-security-and-access-rights - the DACL access check, the logon-SID advice for session isolation.
13. Launch (shell verbs) - https://learn.microsoft.com/en-us/windows/win32/shell/launch - the "runas" verb definition.
14. Time Stamping Authenticode Signatures - https://learn.microsoft.com/en-us/windows/win32/seccrypto/time-stamping-authenticode-signatures - "Always time-stamp your Authenticode signatures", SHA-256 and RFC 3161 recommendations, the `signtool` example.
15. SignTool - https://learn.microsoft.com/en-us/windows-hardware/drivers/devtest/signtool - the operations (`sign`, `verify`, `timestamp`) and the `/fd`, `/tr`, `/td`, `/sha1`, `/a`, `/f`, `/p`, `/pa` options.
16. New-SelfSignedCertificate - https://learn.microsoft.com/en-us/powershell/module/pki/new-selfsignedcertificate - the parameter list (`-Type`, `-KeyUsage`, `-CertStoreLocation`, `-NotAfter`, `-KeyExportPolicy`); the `-Type` value names were not read.
17. Microsoft Defender SmartScreen - https://learn.microsoft.com/en-us/windows/security/operating-system-security/virus-and-threat-protection/microsoft-defender-smartscreen/ - the reputation-based protection.
18. Artifact Signing overview - https://learn.microsoft.com/en-us/azure/artifact-signing/overview - the features, the Basic/Premium SKUs, Public and Private Trust (page last updated 2026-05-12).
19. Artifact Signing quickstart (eligibility) - https://learn.microsoft.com/en-us/azure/trusted-signing/quickstart - "Public Trust certificates are available to organizations in the United States, Canada, the European Union, the United Kingdom, Australia, New Zealand, Japan, South Korea, Singapore, Switzerland, Norway, and Israel. Individual developers must be located in the United States or Canada", identity validation only in the Azure portal.
20. Artifact Signing pricing - https://azure.microsoft.com/en-us/products/artifact-signing (FAQ) and https://learn.microsoft.com/en-us/azure/artifact-signing/how-to-change-sku - Basic $9.99/month for 5,000 signatures, Premium $99.99/month for 100,000, $0.005 per additional signature.

Raymond Chen, The Old New Thing (full text read via the WordPress JSON API):

21. "Why is it so hard to write a program that requires UI Access privilege?" (2012-12-13) - https://devblogs.microsoft.com/oldnewthing/20121213-00/ - "The program needs to be digitally signed, and it needs to go into the system32 directory ... Because UI Access bypasses User Interface Privilege Isolation (UIPI) security measures."
22. "How can I check the integrity level of my process?" (2022-10-17) - https://devblogs.microsoft.com/oldnewthing/20221017-00/ - "There's also an unnamed integrity level that is SECURITY_MANDATORY_MEDIUM_RID + 0x10 which is assigned to medium integrity applications with UIAccess rights."

Primary security research (authoritative on the implementation, a secondary source for product behaviour):

23. Project Zero, "Bypassing Administrator Protection by Abusing UI Access", James Forshaw, 2026-02-12 - https://projectzero.google/2026/02/windows-administrator-protection.html - the service-side checks (manifest, signature trusted by the local machine root store, admin-only directory), the IL rules per caller type, "it does not show the consent prompt", what the flag does and does not bypass, and the Administrator Protection discussion.

Prior art:

24. AutoHotkeyUX, `inc/EnableUIAccess.ahk` (branch `main`) - https://github.com/AutoHotkey/AutoHotkeyUX/blob/main/inc/EnableUIAccess.ahk - the working implementation: machine Root store, self-signed certificate with code-signing EKU and expiry 9999, manifest patch of `uiAccess="true"`, then signing ("otherwise uiAccess attribute is ignored"). GPL - described, not copied.
25. AutoHotkey docs, "Using the Program" (the "Run with UI Access" section) - the installer steps (copy to `*_UIA.exe`, set `uiAccess` in the embedded manifest, create a self-signed certificate named "AutoHotkey", sign each UIA file) and the documented limits (Program Files only, per-computer certificate, cannot be started via CreateProcess, cannot be modified, "a different integrity level than other programs"). The text was read from the mirror https://ahk4.us/docs/Program.htm (the v1 documentation set); the v2 wording was read from the v2 mirror https://doggy8088.github.io/AutoHotkeyDocs/docs/Program.htm - the official pages are https://www.autohotkey.com/docs/v1/Program.htm and https://www.autohotkey.com/docs/v2/Program.htm (the official v2 page did not render its body through the reader used here).
26. AutoHotkey v2 repository layout: `AutoHotkey/AutoHotkey` branch `v2.0` (branches: alpha, controlexist, linecontext, packaging, ptype, v1.1, v2.0) with a `packaging` directory; the UI Access logic lives in the separate `AutoHotkey/AutoHotkeyUX` repository (`install.ahk`, `ui-setup.ahk`, `inc/EnableUIAccess.ahk`).

Crate and secondary:

27. docs.rs, `windows 0.62.2` feature list - https://docs.rs/crate/windows/0.62.2/features - confirms every `windows` feature the project enables (`Win32_UI_Input_KeyboardAndMouse`, `Win32_UI_WindowsAndMessaging`, `Win32_UI_Input`, `Win32_UI_Accessibility`, `Win32_System_Threading`, `Win32_System_RemoteDesktop`, `Win32_Security`). `Cargo.lock:292-293` pins `windows 0.62.2`.
28. Stack Overflow 52696285, "LowLevelKeyboardProc being called for elevated applications when run as non-elevated" - https://stackoverflow.com/questions/52696285/lowlevelkeyboardproc-being-called-for-elevated-applications-when-run-as-non-elev - used only as a pointer to the UIPI/uiAccess answer; the claim itself is carried by sources 2, 3 and 23.
29. dumb-alt-tab research notes - https://github.com/skeeto/dumb-alt-tab/blob/master/docs/alt-tab-research.md - prior-art corroboration that "UIPI prevents a non-elevated/non-UIAccess switcher from observing keys destined for elevated windows or the secure desktop".
30. OV code-signing price comparison - https://ssl.sh/compare/best-code-signing-certificate/ (secondary, prices verified 2026-11-10): SSL.com OV $129/yr, Sectigo OV $345, DigiCert OV $438.24, DigiCert EV $617.52.
31. SignPath Foundation open-source program - https://signpath.org/open-source - the application URL is known from community reports; the page itself was not readable in this session, so the eligibility rules and the resulting certificate's trust chain are UNVERIFIED. A community report of a declined application (insufficient traction) is at https://github.com/Arsarneq/docent/issues/72.

## Verdict

VERDICT: PARTIAL - every question is answered from primary sources except the exact failure mode when a uiAccess requirement is missing, the inheritance of the UI Access token flag by CreateProcess children, the integrity-level gate (if any) on out-of-context WinEvent hooks, the content of the "Allow UIAccess applications to prompt for elevation" policy, and the SignPath program details. Nine probes are listed for the owner.
