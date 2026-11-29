agy : root agent idle; waiting for 1 background task(s) to finish
At D:\flowscale\flowscale-hub\quota_resume.ps1:25 char:15
+ ...   $prompt | agy --model $(if ($env:FLOWSCALE_AGY_MODEL) { $env:FLOWSC ...
+                 ~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
    + CategoryInfo          : NotSpecified: (root agent idle...sk(s) to finish:String) [], RemoteException
    + FullyQualifiedErrorId : NativeCommandError
 
Running `fgbench.ps1` on `D:\flowscale-ab\exp` (`-Label c14-uncovered-gate`; prompt path `D:\flowscale-abexp` lacked `\`, `D:\flowscale-ab\exp` exists). Waiting for completion.
Done. Bench ran on `D:\flowscale-ab\exp` (`-Label c14-uncovered-gate`), stamp `20261122-233322`.
Report written: [agy_report.md](file:///D:/flowscale/flowscale-hub/agy_report.md).
`RESULT 20261122-233322 improved 198 regressed 21`. No code edits, no git. Skipped: none (non-fatal `Get-FileHash` missing in PowerShell left `interp_hash` blank in `meta.txt`).

