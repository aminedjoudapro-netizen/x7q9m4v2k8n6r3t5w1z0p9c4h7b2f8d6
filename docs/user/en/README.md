# SystemWorks offline user guide

[Read the French guide](../fr/README.md)

This guide covers the Windows 0.1 development client. Scans are free and can run offline without an account. If you use a build from before the Account menu was added, follow the sections on scanning, history and recovery.

## Run a free scan

1. On Windows x64 with the Microsoft Edge WebView2 Runtime already installed, open **SystemWorks** from the Start menu if you installed the app. If you have the standalone executable, open `SystemWorks.exe`.
2. In **Overview**, select **Run a scan**. The scan reads Windows diagnostic data and hardware measurements under your usual Windows account.
3. Wait for **Scan complete and saved**. SystemWorks keeps up to twenty reports in the local history for that Windows account.

## Read results and find a report

- In **Diagnostics**, expand rows under **Findings and recommendations** and **Windows checks** to see the evidence, confidence, recommendations or check status. A finding records an observation. Its cause may remain undetermined.
- **Needs review** takes priority. Otherwise, **Partial coverage** means the report lists no checks or a check has a status other than **Checked**.
- **Hardware** shows the latest snapshot. A measurement marked **Unavailable** could not be obtained.
- In **History**, select a scan by date. **Back to history** returns focus to the report button if the entry is still available.

## Use the keyboard and adjust the display

- Use **Tab** and **Shift + Tab** to move between controls. Press **Enter** or **Space** on a button or a diagnostic detail.
- Press **Ctrl + K** to open **Search**. Type a page name or a term from the latest scan. Use the arrow keys to move between results, **Enter** to open the selected result and **Esc** to close search.
- In **Settings**, select **Interface language**, **Theme** or **Reduce motion**. Some technical text in older reports remains in its original language.

## Check and restore history

1. Open **Recovery**. If the status is unavailable, select **Check again**. On first launch, **History missing** is normal until the first scan is saved.
2. If **Valid backup available** appears, select **Restore history**. This replaces the active history file with the last valid backup. Scans made after that backup may be missing from the restored history.
3. Select **Cancel** or press **Esc** to close the dialog. To continue, select **Confirm restore**. After **History restored and verified**, open **History** to read the recovered reports.

If the details say history is busy, close other SystemWorks windows and select **Check again**. If the error persists, record the message and relevant details for support. [How history recovery works](../../REPAIR_CATALOG.md)

## Keep your data private

Scans and results stay on the device. SystemWorks saves desktop reports as readable JSON in `%LOCALAPPDATA%\local.systemworks.desktop\reports`. Anyone with access to the Windows profile can read these files. Uninstalling the app keeps the reports directory.

When asking for help, share only the necessary details, such as the check name, status and relevant error code. Review excerpts and screenshots before sharing. A full report or backup can reveal device configuration. Keep raw reports, passwords, profile photos, licences and device identifiers out of public posts. [Local data and threat model](../../THREAT_MODEL.md)

If you have `sw-report.exe`, run `.\sw-report.exe` from PowerShell in the executable’s directory. It prints a JSON report to the terminal. Treat the output as a private report. Manage desktop history in the graphical app. [JSON report interface](../../INTERFACES.md)

## Use the Account menu

In a build that includes the Account menu, **Guest** or your avatar appears at the bottom of the sidebar. The menu was validated on Windows 10 x64. Windows 11 validation is pending.

- Guest. Open **Guest** at the bottom of the sidebar. Free scans remain available without registration.
- Local account. Select **Create an account**, then enter a username, display name and password. The profile belongs to the current Windows account and works offline. Use **Sign in** and **Sign out** to start and end the SystemWorks session.
- Password. After signing in, open **Account security**, enter your current password, then enter and confirm the new one. Select **Change password**. Email recovery is outside the scope of the local account.
- Avatar. In **My profile**, use **Choose a photo** or **Remove photo**, then select **Save**. The menu uses initials when the profile has no photo.
- Per-device license. Choose **Activate a license** from the guest menu or from **Subscription and billing**. Paste the signed text issued for your installation or use **Import a license file**, then select **Activate a license** in the form. The client checks the signature, validity period and local installation ID. To return to the free plan, sign in, open **Manage devices**, then select **Remove activation** and **Confirm removal**.
- Billing. **Subscription and billing** displays the plan and any expiration date. Payments and invoicing remain outside the app.
