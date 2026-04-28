# scaffold

基于模板的项目脚手架生成工具，支持交互式和非交互式两种使用方式。

## 目录结构

```
.
├── cli/          # CLI 工具源码（Rust）
└── templates/    # 模板目录
```

## 构建

```bash
cd cli
cargo build --release
# 产物：cli/target/release/scaffold
```

## 使用

### 交互式（推荐）

```bash
scaffold new --templates ./templates
```

也可以直接指定模板 id 和输出目录，跳过对应的选择步骤：

```bash
scaffold new web-react ./my-app --templates ./templates
```

### 非交互式

```bash
scaffold generate web-react ./my-app \
  --templates ./templates \
  --name my-app \
  --typescript \
  --pm pnpm \
  --modules tailwind
```

````列出可用模板

```bash
scaffold list --templates ./templates
````

## 模板

模板位于 `templates/` 目录，每个模板包含：

| 文件          | 说明                      |
| ------------- | ------------------------- |
| `meta.json`   | 模板元数据、variants 配置 |
| `schema.json` | 用户输入字段定义          |
| `files/`      | 基础模板文件              |
| `modules/`    | 可选模块                  |

### 内置模板

**web-react** — React + Vite

- TypeScript / JavaScript 可选
- 包管理器：npm / pnpm / yarn
- 可选模块：`tailwind`（Tailwind CSS v4）

### 模板变量

文件内容和文件名均支持 [Handlebars](https://handlebarsjs.com/) 语法：

```handlebars
{{projectName}}

{{#if useTypeScript}}
  import type { FC } from 'react'
{{/if}}
```

详细规范见 [TEMPLATE_SPEC.md](./TEMPLATE_SPEC.md)。
