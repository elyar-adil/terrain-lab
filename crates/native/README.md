# Terrain Lab 原生工具

面向 Agent 的无窗口 Rust 命令行。在仓库根目录用稳定版 Rust 编译，运行时不需要浏览器、Node、Tauri、Unreal、显卡或网络。当前提供离线单帧渲染。

```sh
cargo build --release --locked -p terrain-lab
target/release/terrain-lab generate crates/native/beijing.json district 0
target/release/terrain-lab render district/city.json district/view.json preview.png
```

## 生成和修改

`generate` 的第三个参数是从 0 开始的聚落序号，省略时为 0。输出目录须为新目录。所有命令在标准输出写入一条 JSON，成功返回 0，常规错误返回 1 和 `{"ok":false,"error":"…"}`。使用 `--help` 查看参数。

| 文件 | 内容 |
| --- | --- |
| config.json | 实际使用的 SimulationConfig，包含随机种子 |
| height.f32 | 按行排列的小端 f32 高程，单位米，边长为 gridSize |
| terrain.png | 地表正射图 |
| city.json | 所选城市的 ModernCity，含原始坐标、道路、地块和建筑编号 |
| view.json | 以最高建筑附近为目标的初始视角 |

从 beijing.json 复制配置。cityProfile 支持 auto、beijing、shanghai、chongqing、kuitun。地貌与气候独立配置，上海可用 coastal，重庆可用 hills，奎屯可用 plains 和 arid。生成结果代表城市风格，未采用真实城市地图。

编辑 view.json 后单独调用 `render`。eye 和 target 为城市局部米坐标，Y 向上，X、Z 来自 city.frame.to_local。sun 是指向太阳的方向向量。fov 是垂直视角，单位度，范围 15 至 110。width 和 height 各为 64 至 4096。radius 是以 target 为中心的近景裁切半径，范围 60 至 600 米。输出路径会被覆盖。

Agent 可复制 city.json，在同一目录下编辑 buildings 的 floors、heightMetres 或 footprint，再固定视角渲染不同版本。保留编号及引用关系，使用可信的生成器输出。道路拓扑修改需要同步节点、道路与车道引用。检查返回的 stats.warnings 和渲染图，尤其是坡度。统计针对近景源场景，未计入远景简模。

## 渲染范围

原生 CPU 光栅器直接读取 Rust 顶点和实例，支持近裁剪、透视校正、深度遮挡、方向光阴影、近景接触暗化和超采样。远景楼体按建筑轮廓拉伸。相邻的 height.f32、config.json 和 terrain.png 用于周边地形，只有城市方案时用平面。街区内仍共用水平基面。立面、玻璃、树冠与招牌采用简化材质，尚未实现真实反射、全局光照或交互漫游。
