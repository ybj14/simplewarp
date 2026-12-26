# SimpleWarp Dev

本地专用分支。运行 `script/bundle_local_dev`，产物位于 `target/debug/SimpleWarp Dev.app`，独立 bundle ID 为 `dev.simplewarp.SimpleWarpDev`。构建需要已安装的兼容 SimpleWarp 资源。只有 Command Line Tools 时使用上级目录的 protoc/bin/protoc 和 shaders.metallib，改 Metal 着色器需安装完整 Metal 工具链并重编。debug 运行可能按源码位置读取资源，请保留工作目录。不要覆盖正式版。

首次使用把 providers.dev.example.toml 复制到 ~/.simplewarp-dev/providers.toml。使用时点击 AI 输入区右下角的模型按钮，或输入 /model。回车只更改当前面板，⌘ 回车会保存到执行配置。默认选「跟随配置」，每次新请求读取 default_model。保存后无需重启，标签在下次刷新或提交时更新。选择固定模型后会忽略配置中的默认模型。缺失、拼错或多余字段会使跟随配置报错。进行中的请求不切换模型。

- glm-5.4 使用 OpenCode 的智谱 Coding Plan 凭据。
- minimax-m4 和 k3.1-pro 分别使用 ZCode 的 minimax 和 moonshot-kimi 凭据。
- auto-fallback 使用本地 fallback-bridge 的口令和 127.0.0.1:18791/v1/messages。桥接按自身策略处理重试、冷却和供应商顺序。切换和回退时会向所选供应商发送本轮所需的对话上下文。桥接不可用时会报错。

配置文件仅选择已有路由。增添新直连供应商需要修改 app/src/dev_routes.rs，以免把现有密钥发送到任意 URL。CLI 使用应用内 Contents/MacOS/simplewarp model list 或 agent run --model 加上述 ID。
