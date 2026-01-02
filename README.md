# kir - 一个简单的中间语言

# 特性
- 系统无关
- 易于生成和解析
- SSA 形式(Single Static Assignment)

# 语法

kir 程序由函数组成，每个函数包含基本块。基本块由指令组成。

## 类型系统

kir 支持以下基本类型：
- iN: N 位整数类型 (例如 i1, i8, i16, i32, i64)
- fN: N 位浮点数类型 (例如 f32, f64)
- uN: N 位无符号整数类型 (例如 u8, u16, u32, u64)
- ptr<T>: 指针类型
- unit: 无返回值类型
- array[N x T]: 固定大小数组类型，包含 N 个类型为 T 的元素
- struct { T1, T2, ..., Tn }: 结构体类型，包含多个字段，每个字段可以是不同类型
- func(T1, T2, ..., Tn) -> Tr: 函数类型，接受参数类型 T1 到 Tn，返回类型 Tr
- SIMD 向量类型 (后续版本支持)
- 特殊类型: label、metadata

## 指令集
kir 支持以下指令：
- 内存操作指令: alloc_stack, alloc_heap, load, store, free_heap
- 算术运算: add, sub, mul, div, rem, and, or, xor, not, neg
- 比较运算: eq, ne, lt, le, gt, ge
- 控制流: br, br_cond, ret, switch, select
- SSA 指令: phi
- 函数调用: call
- 指针操作: get_element_ptr, ptr_cast
- 系统调用: syscall

## 模块与导入
kir 支持模块化编程，可以通过 import 语句导入其他 kir 模块
```
import "module.kir" as mod
export {
    func1,
    func2,
    struct1
}
```

## 标准库
kir 提供了一个简单的运行时库，包含以下常用函数：

### I/O
- `decl print(ptr<i8> fmt, ...) -> unit`: 格式化输出 (类似 C 的 printf)
- `decl input(ptr<i8> fmt, ...) -> i32`: 格式化输入 (类似 C 的 scanf)
- `decl println(ptr<i8> s) -> unit`: 输出字符串并换行

### 内存管理
- `decl kir_malloc(i64 size) -> ptr<unit>`: 分配堆内存
- `decl kir_free(ptr<unit> p) -> unit`: 释放堆内存

## 示例
下面是一个简单的 kir 程序示例，展示了 SSA 形式和控制流：
```
func max(i32 %a, i32 %b) -> i32 {
entry:
    %cond = gt i32 %a, %b
    br_cond %cond, then, else

then:
    br merge

else:
    br merge

merge:
    %result = phi i32 [%a, then], [%b, else]
    ret i32 %result
}

func main() -> i32 {
entry:
    %x = alloc_stack i32
    store i32 10, i32* %x
    %val = load i32, i32* %x
    %res = call i32 @max(i32 %val, i32 20)
    ret i32 %res
}
```