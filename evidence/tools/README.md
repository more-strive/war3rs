# REA 取证工具

本机共享入口：`D:/tools/rea-snapshots/rea-job.mjs`。
目标包括原版 War3.exe 启动壳及 Game.dll 引擎。每次取证核对目标文件哈希和共享会话当前目标。

复用共享会话，不重复启动冷桥，不终止共享进程。任务明确候选地址、字段和待回答问题；结果按 `evidence/README.md` 登记。

REA 输出须解析 `content[].text` 中的 JSON 及 `normalized_result`；失败、空结果、isError 不构成语义证据。每项结论记录目标身份、原始输出路径、地址、适用范围与未决项。
