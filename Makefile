.PHONY: all build check test lint fmt clean run web sim

# 默认目标
all: lint build

# 编译
build:
	cargo build --release

# 检查（不编译）
check:
	cargo check

# 测试
test:
	cargo test

# Lint 检查
lint:
	cargo clippy --all-targets -- -D warnings

# 格式化
fmt:
	cargo fmt

# 格式化检查（CI 用）
fmt-check:
	cargo fmt -- --check

# 清理
clean:
	cargo clean

# 运行 Web 服务器
web:
	cargo run --release -- web

# 运行跑得快模拟
sim:
	cargo run --release -- pdk

# 运行 Bubble 模拟
bubble:
	cargo run --release

# 修复 lint 问题
fix:
	cargo clippy --fix --allow-dirty --allow-staged
	cargo fmt

# 完整检查（CI 用）
ci: fmt-check lint test build
