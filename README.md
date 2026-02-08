# cppp

g++ 错误信息美化工具。作为 g++ 的透明 wrapper，用 [ariadne](https://github.com/zesterer/ariadne) 重新渲染诊断信息，并简化冗长的模板类型、将常见错误重写为更易读的表述。

## 效果对比

**原始 g++ 输出：**
```
test.cpp:9:13: error: could not convert 'names' from
'vector<std::__cxx11::basic_string<char>>' to 'vector<int>'
    9 |     process(names);
      |             ^~~~~
```

**cppp 输出（`--cppp-lang=zh`）：**
```
Error: 无法将 `vector<std::string>` 转换为 `vector<int>`
   ╭─[ test.cpp:9:13 ]
   │
 9 │     process(names);
   │             ┬
   │             ╰── 无法将 `vector<std::string>` 转换为 `vector<int>`
───╯
```

## 安装

```bash
cargo install --path .
```

## 使用

直接替代 `g++` 使用：

```bash
cppp file.cpp -o file           # 美化输出（默认英文）
cppp --cppp-lang=zh file.cpp    # 中文错误消息
cppp --cppp-raw file.cpp        # 透传原始 g++ 输出
```

语言也可通过环境变量设置：

```bash
export CPPP_LANG=zh
cppp file.cpp
```

### cppp 专有参数

| 参数 | 说明 |
|------|------|
| `--cppp-lang=zh` | 中文错误消息 |
| `--cppp-lang=en` | 英文错误消息（默认） |
| `--cppp-raw` | 不美化，透传原始 g++ 输出 |

所有其他参数原样传递给 g++。

## 功能

### 模板类型简化

自动将冗长的 STL 类型缩写为常见形式：

| 原始 | 简化 |
|------|------|
| `std::__cxx11::basic_string<char, std::char_traits<char>, std::allocator<char>>` | `std::string` |
| `std::vector<T, std::allocator<T>>` | `std::vector<T>` |
| `std::map<K, V, std::less<K>, std::allocator<std::pair<const K, V>>>` | `std::map<K, V>` |
| `std::set<T, std::less<T>, std::allocator<T>>` | `std::set<T>` |
| `std::unique_ptr<T, std::default_delete<T>>` | `std::unique_ptr<T>` |
| `std::unordered_map<K, V, std::hash<K>, std::equal_to<K>, ...>` | `std::unordered_map<K, V>` |

嵌套模板通过迭代简化处理。

### 语义错误重写

将常见 g++ 错误模式重写为更直观的描述（支持中/英文）：

| g++ 原始消息 | cppp 重写（中文） |
|-------------|-----------------|
| `'x' was not declared in this scope` | `` `x` 未在此作用域中声明 `` |
| `could not convert 'a' from 'T1' to 'T2'` | `` 无法将 `T1` 转换为 `T2` `` |
| `no matching function for call to 'f'` | `` 函数 `f` 不接受参数类型 ... `` |
| `expected ';' before 'return'` | `` 在 `return` 之前缺少 `;` `` |

### 容错

任何环节失败都回退到原始 g++ 输出，绝不丢失信息。

## 要求

- Rust 2024 edition
- g++ (GCC 11+ 推荐，需要 `-fdiagnostics-column-unit=byte` 支持)

## 许可证

MIT
