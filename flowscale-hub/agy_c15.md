agy : root agent idle; waiting for 1 background task(s) to finish
At D:\flowscale\flowscale-hub\quota_resume.ps1:25 char:15
+ ...   $prompt | agy --model $(if ($env:FLOWSCALE_AGY_MODEL) { $env:FLOWSC ...
+                 ~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
    + CategoryInfo          : NotSpecified: (root agent idle...sk(s) to finish:String) [], RemoteException
    + FullyQualifiedErrorId : NativeCommandError
 
Run started on `D:\flowscale-ab\exp` (label `c15-layer`). Wait for finish.
Done. Report written to [agy_report.md](file:///D:/flowscale/flowscale-hub/agy_report.md).

`RESULT 20261122-235718 improved 212 regressed 19` (source `D:\flowscale-ab\exp`, label `c15-layer`, zero build/crash errors).

