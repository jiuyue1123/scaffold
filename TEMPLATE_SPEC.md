# 模板系统 DSL 规范

## 1. 目录结构

```
templates/
├── registry.json              # 模板注册表
└── <template-id>/            # 模板目录
    ├── meta.json             # 模板元数据
    ├── schema.json           # 用户输入配置
    ├── README.md             # 模板说明文档
    ├── files/                # 基础模板文件
    │   ├── **/*              # 所有文件支持模板变量替换
    │   └── *.tpl             # .tpl 后缀文件会去掉后缀
    └── modules/              # 可选模块
        └── <module-id>/      # 模块目录
            ├── meta.json     # 模块元数据
            └── files/        # 模块文件（覆盖/新增）
```

## 2. registry.json

模板注册表，列出所有可用的基础模板。

```json
{
  "bases": [
    {
      "id": "web-react",
      "name": "React Web App",
      "repo": "https://github.com/xxx/templates",
      "version": "1.0.0",
      "tags": ["web", "react", "spa"]
    }
  ]
}
```

## 3. meta.json (模板)

基础模板的元数据配置。

```json
{
  "id": "web-react",
  "type": "base",
  "name": "React Web App",
  "version": "1.0.0",
  "description": "React + Vite + TypeScript template",
  "tech": ["react", "vite", "typescript"],
  "entry": "files",
  "modulesDir": "modules"
}
```

### 字段说明

- `id`: 模板唯一标识
- `type`: 固定为 `"base"`
- `name`: 显示名称
- `version`: 语义化版本号
- `description`: 描述
- `tech`: 技术栈标签
- `entry`: 模板文件入口目录，默认 `"files"`
- `modulesDir`: 模块目录，默认 `"modules"`

## 4. schema.json

定义用户输入的字段和验证规则。

```json
{
  "fields": [
    {
      "name": "projectName",
      "type": "string",
      "label": "项目名称",
      "required": true,
      "default": "my-app",
      "validation": {
        "pattern": "^[a-z0-9][a-z0-9-]*$",
        "message": "只能包含小写字母、数字和连字符"
      }
    },
    {
      "name": "useTypeScript",
      "type": "boolean",
      "label": "使用 TypeScript",
      "default": true
    },
    {
      "name": "packageManager",
      "type": "enum",
      "label": "包管理器",
      "options": ["npm", "pnpm", "yarn"],
      "default": "pnpm"
    },
    {
      "name": "modules",
      "type": "multiselect",
      "label": "可选模块",
      "options": ["router", "state-management", "tailwind"],
      "default": []
    }
  ]
}
```

### 字段类型

- `string`: 字符串输入
- `boolean`: 布尔选择
- `enum`: 单选（下拉或单选按钮）
- `multiselect`: 多选（复选框）

### 验证规则

- `required`: 是否必填
- `validation.pattern`: 正则表达式
- `validation.message`: 验证失败提示

## 5. meta.json (模块)

模块的元数据和文件操作配置。

```json
{
  "id": "tailwind",
  "type": "module",
  "name": "Tailwind CSS",
  "description": "Add Tailwind CSS v4 support",
  "version": "1.0.0",
  "dependencies": ["postcss"],
  "conflicts": ["unocss"],
  "conditions": {
    "useTypeScript": true
  },
  "patches": [
    {
      "file": "package.json.tpl",
      "action": "merge",
      "path": "dependencies",
      "content": {
        "tailwindcss": "^4.1.0"
      }
    },
    {
      "file": "package.json.tpl",
      "action": "merge",
      "path": "devDependencies",
      "content": {
        "@tailwindcss/vite": "^4.1.0"
      }
    },
    {
      "file": "src/index.css",
      "action": "prepend",
      "content": "@import \"tailwindcss\";\n"

```

    }

],
"variants": {
"useTypeScript": {
"true": {
"include": ["**/*.ts", "**/*.tsx"],
"exclude": ["**/*.js", "**/*.jsx"]
},
"false": {
"include": ["**/*.js", "**/*.jsx"],
"exclude": ["**/*.ts", "**/*.tsx"]
}
}
}
}

````

### 字段说明

- `id`: 模块唯一标识
- `type`: 固定为 `"module"`
- `name`: 显示名称
- `description`: 描述
- `version`: 版本号
- `dependencies`: 依赖的其他模块（会自动安装）
- `conflicts`: 冲突的模块（不能同时选择）
- `conditions`: 启用条件（基于 schema 字段）
- `patches`: 文件补丁操作
- `variants`: 变体配置（根据条件选择不同文件）
### patches 操作类型

#### merge - 合并 JSON 对象

```json
{
  "file": "package.json.tpl",
  "action": "merge",
  "path": "dependencies",
  "content": {
    "react-router-dom": "^6.0.0"
  }
}
````

#### append - 追加到文件末尾

```json
{
  "file": "vite.config.ts",
  "action": "append",
  "content": "\n// Custom config\n"
}
```

#### prepend - 插入到文件开头

```json
{
  "file": "src/main.tsx",
  "action": "prepend",
  "content": "import './styles/global.css'\n"
}
```

#### replace - 替换文本

```json
{
  "file": "src/App.tsx",
  "action": "replace",
  "search": "export default App",
  "replace": "export default App\n\n// Enhanced by module"
}
```

#### insert - 在指定位置插入

```json
{
  "file": "vite.config.ts",
  "action": "insert",
  "after": "import react from '@vitejs/plugin-react'",
  "content": "\nimport tailwindcss from '@tailwindcss/vite'"
}
```

## 6. 模板变量

所有文件内容支持 Handlebars 语法的模板变量。

### 基础变量

```handlebars
{{projectName}}
{{packageManager}}
{{useTypeScript}}
```

### 条件渲染

```handlebars
{{#if useTypeScript}}
  import type { FC } from 'react'
{{else}}
  // @ts-check
{{/if}}
```

### 循环

```handlebars
{{#each modules}}
  -
  {{this}}
{{/each}}
```

### 文件名变量

文件名也支持模板变量：

```
files/{{#if useTypeScript}}App.tsx{{else}}App.jsx{{/if}}
```

## 7. 文件处理规则

### 基础模板文件

1. 所有文件内容进行模板变量替换
2. `.tpl` 后缀文件会去掉后缀（如 `package.json.tpl` → `package.json`）
3. 文件名支持模板变量

### 模块文件

1. 模块的 `files/` 目录结构会覆盖/合并到基础模板
2. 同名文件默认覆盖，除非在 `patches` 中指定合并策略
3. 支持 `variants` 根据条件选择不同文件

### 变体处理

当定义了 `variants` 时：

```
modules/router/files/
├── src/
│   ├── router.ts      # useTypeScript=true 时使用
│   └── router.js      # useTypeScript=false 时使用
```

根据 `variants.useTypeScript` 配置自动选择对应文件。

`variants` 中每个规则支持以下字段：

- `include`: 当前 variant 包含的文件列表（glob）
- `exclude`: 当前 variant 排除的文件列表（glob）
- `patches`: 当前 variant 额外执行的 patch 操作
- `rename`: 文件输出重命名映射，key 为源文件名，value 为输出文件名

`rename` 适用于需要为不同 variant 提供完全独立文件（而非 patch）的场景，例如 JS/TS 使用不同的 `package.json`：

```json
{
  "variants": {
    "useTypeScript": {
      "true": {
        "exclude": ["package-js.json.tpl"]
      },
      "false": {
        "include": ["package-js.json.tpl"],
        "exclude": ["package.json.tpl"],
        "rename": {
          "package-js.json.tpl": "package.json"
        }
      }
    }
  }
}
```

## 8. 生成流程

```
1. 解析 schema.json，收集用户输入
2. 根据用户选择的 modules，加载对应模块
3. 检查模块依赖和冲突
4. 应用 conditions 过滤模块
5. 复制基础模板文件
6. 应用模块的 variants 选择文件
7. 复制/覆盖模块文件
8. 执行 patches 操作
9. 对所有文件进行模板变量替换
10. 生成最终项目
```

## 9. 示例：完整的 Router 模块

```json
{
  "id": "router",
  "type": "module",
  "name": "React Router",
  "description": "Add React Router v6 for routing",
  "version": "1.0.0",
  "patches": [
    {
      "file": "package.json.tpl",
      "action": "merge",
      "path": "dependencies",
      "content": {
        "react-router-dom": "^6.28.0"
      }
    },
    {
      "file": "src/main.{{#if useTypeScript}}tsx{{else}}jsx{{/if}}",
      "action": "replace",
      "search": "import App from './App'",
      "replace": "import App from './App'\nimport { BrowserRouter } from 'react-router-dom'"
    },
    {
      "file": "src/main.{{#if useTypeScript}}tsx{{else}}jsx{{/if}}",
      "action": "replace",
      "search": "<App />",
      "replace": "<BrowserRouter>\n    <App />\n  </BrowserRouter>"
    }
  ],
  "variants": {
    "useTypeScript": {
      "true": {
        "include": ["**/*.ts", "**/*.tsx"]
      },
      "false": {
        "include": ["**/*.js", "**/*.jsx"]
      }
    }
  }
}
```

## 10. 错误处理

### 模块冲突

```
Error: Module 'tailwind' conflicts with 'unocss'
```

### 缺少依赖

```
Error: Module 'router-auth' requires 'router' to be installed
```

### 条件不满足

```
Warning: Module 'typescript-utils' requires useTypeScript=true, skipped
```

## 11. Hooks（生命周期钩子）

在 `meta.json` 中通过 `hooks` 字段定义生命周期钩子，在生成流程的特定阶段自动执行。

```json
{
  "hooks": {
    "postGenerate": [
      {
        "type": "prompt",
        "message": "是否现在安装依赖？",
        "command": "{{packageManager}} install"
      }
    ]
  }
}
```

### 支持的钩子时机

| 钩子           | 触发时机               |
| -------------- | ---------------------- |
| `postGenerate` | 项目文件全部生成完毕后 |

### Hook 类型

#### command — 直接执行命令

```json
{
  "type": "command",
  "command": "git init"
}
```

#### prompt — 询问用户后执行

```json
{
  "type": "prompt",
  "message": "是否现在安装依赖？",
  "command": "{{packageManager}} install"
}
```

- `command` 字段支持模板变量（Handlebars 语法）
- 命令在生成的项目目录下执行

## 12. 扩展建议

### 支持远程模块

```json
{
  "modules": [
    {
      "id": "custom-module",
      "source": "https://github.com/xxx/module.git",
      "version": "1.0.0"
    }
  ]
}
```

### 支持交互式问题

```json
{
  "name": "apiUrl",
  "type": "string",
  "label": "API 地址",
  "prompt": "请输入后端 API 地址",
  "when": {
    "modules": ["api-client"]
  }
}
```
