# scaffold

基于模板的项目脚手架生成工具，支持交互式和非交互式两种使用方式。

## 安装

从 [Releases](https://github.com/jiuyue1123/scaffold/releases) 下载对应平台的可执行文件：

| 平台                | 文件                            |
| ------------------- | ------------------------------- |
| Linux x86_64        | `scaffold-linux-x86_64.tar.gz`  |
| Linux aarch64       | `scaffold-linux-aarch64.tar.gz` |
| macOS x86_64        | `scaffold-macos-x86_64.tar.gz`  |
| macOS Apple Silicon | `scaffold-macos-aarch64.tar.gz` |
| Windows x86_64      | `scaffold-windows-x86_64.zip`   |

解压后将 `scaffold` 可执行文件放入 PATH 即可。

## 快速开始

```bash
# 1. 拉取模板仓库
scaffold sync --repo https://github.com/jiuyue1123/scaffold-templates

# 2. 交互式创建项目
scaffold new
```

## 命令

### sync — 同步模板仓库

```bash
# 首次拉取
scaffold sync --repo https://github.com/jiuyue1123/scaffold-templates

# 更新到最新
scaffold sync
```

### new — 交互式创建项目

```bash
scaffold new
```

也可以跳过部分选择步骤：

```bash
scaffold new web-react ./my-app
```

### generate — 非交互式创建项目

```bash
scaffold generate web-react ./my-app \
  --name my-app \
  --typescript \
  --pm pnpm \
  --modules tailwind,react-router,zustand
```

### list — 列出可用模板

```bash
scaffold list
```

## 模板

模板仓库：https://github.com/jiuyue1123/scaffold-templates

| 模板        | 说明                                       |
| ----------- | ------------------------------------------ |
| `web-react` | React + Vite，支持 TypeScript / JavaScript |

可选模块：`tailwind`、`react-router`、`zustand`

详细规范见 [TEMPLATE_SPEC.md](./TEMPLATE_SPEC.md)。

## 从源码构建

```bash
cd cli
cargo build --release
# 产物：cli/target/release/scaffold
```

## 发布新版本

推送 tag 即可触发 GitHub Actions 自动构建并发布 Releases：

```bash
git tag v0.1.0
git push origin v0.1.0
```
