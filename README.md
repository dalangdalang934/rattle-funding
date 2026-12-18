# Rattle Funding

Fixed-point premium index, eight-hour perpetual funding and dated futures basis in [Anthropic Rattle](https://github.com/anthropics/rattle). The signed clamp is an AnTT contract example for formal verification.

使用 8 位定点数价格和整数基点，离线计算溢价指数、时间加权溢价、利差调整、8 小时资金费率和年化基差。原生内核为有符号限幅函数声明了形式化验证契约。

## Quick start · 运行

```sh
./funding premium 100 101 102
./funding rate 1 5 -75 75 4 8 12
./funding basis 100 99 30
```

| Inputs / 输入 | Rule / 计算 | Output / 结果 |
| --- | --- | --- |
| Index, impact bid, impact ask | (positive part of bid − index, less positive part of index − ask) / index | 100 bps |
| Interest, damper, floor, cap, samples | Weighted premium P = (4 + 2×8 + 3×12) / 6, rounded | 9 bps |
| Eight-hour rate | Clamp P + clamp(interest − P, −damper, damper) to [floor, cap] | 4 bps; simple annualization 4,380 bps |
| Spot, future, days | (future / spot − 1) × 365 / days | −1,217 bps |

## Sampling · 采样假设

Samples represent equally spaced observations in one eight-hour window, oldest first. Weights run from 1 to N. Premium, weighted premium and basis round to integer bps, ties away from zero. Inputs are user supplied; no live contract settings are assumed.

示例的三个观测值用于演示权重，不表示真实采样频率。年化资金费率按当前费率每天三次、全年 365 天简单外推；不是复利或收益预测。基差按到期天数独立计算。不同合约的上下限和结算频率可能不同。

[Funding methodology](https://www.binance.com/en/support/faq/detail/360033525031) · [Rate calculations](src/rates.rt)

## Rattle & AnTT · 构建与契约

Prices and quantities use integer ticks, `SCALE = 100_000_000`; rates use integer basis points, `BPS = 10_000`. The [native kernel](src/clamp.rt) uses `#[total]`, `requires` and `ensures`. [AnTT configuration](proofs/Lib.antt) selects the default proof tactic. These contracts concern the kernel, not the entire financial model.

- `./funding --local test`: Rust 2024 preview (rustc 1.85+, no Cargo). The [preview shim](compat/lib.rs) substitutes the kernel and reuses the domain code. No proof checking.
- `./funding --native test`: use Bazel with the [upstream Rattle toolchain](https://github.com/anthropics/rattle/blob/main/rattle/README.md#building-from-source) at `../anthropics-rattle/rattle` on x86-64 Linux with AVX2. Reference: [3237c14](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56).
- 运行 `./funding --help` 查看参数。Linux x86-64 默认原生构建；其他平台默认本地试算。显式指定 `--native` 不会降级为兼容版。

## Interactive Web Counterparts · 在线交互工具

Related browser workflows by [HoldWins Quant Engineering](https://holdwins.com). These references do not imply identical implementation or rounding.

- [Derivatives market monitor](https://holdwins.com/en/market-intel/) · [合约异动监测](https://holdwins.com/market-intel/)
- [资金费率说明](https://holdwins.com/guides/what-is-funding-rate/)

## Status & License · 验证与许可

Only the local rustc preview was tested. Native x86-64 Linux AVX2 Rattle compilation and AnTT proof checking have not been run. Experimental formal-methods reference, not exchange settlement advice.

仅验证了本地兼容版，尚未执行原生 Rattle 构建及 AnTT 证明检查。本项目用于研究，不作为交易所结算依据。

[MIT License](LICENSE) — Copyright (c) 2026 HoldWins Quant Engineering
