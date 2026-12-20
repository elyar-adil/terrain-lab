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

## 全局光照

旧 view.json 仍可使用。以下参数可直接放到视角对象中。

| 参数 | 默认值 | 作用 |
|---|---|---|
| bounces | 2 | 允许 0 到 4 次漫反射反弹。0 保留直接日照、天空可见性和玻璃反射，适合做同机位对照。 |
| samples | 1 | 每个子像素 1 到 32 条漫反射路径。提高到 4 或 8 可减轻阴影噪点，会增加 CPU 时间。 |

示例机位需要与城市局部坐标对应。先用 generate 生成的 view.json，保持 eye、target、sun 和分辨率不变，只调整 bounces。render 的 JSON 返回值包含实际采用的 bounces 和 samples。

原生 CPU 光栅器先计算可见表面、材质和太阳阴影。间接光使用世界空间三角形加速结构（BVH）追踪余弦加权路径，在每次命中时累积直射光并按表面颜色衰减。天空可见性取决于几何遮挡，镜头外的建筑也能参与光照。玻璃与水面单独追踪一次镜面反射，按菲涅耳近似混合。路面、车漆、水面与屋顶使用 GGX 微表面模型计算太阳高光。降噪依据法线与平面距离过滤辐照度，保留直接阴影及材质细节。小于等于 210 万像素时每像素使用 2×2 超采样。

## 渲染范围

近处树木显示按树种生成的透明叶片，沥青与铺装使用程序生成的纹理。次级光线与阴影使用树冠简模。漫反射光线最远 450 米，玻璃反射最远 850 米。次级光线略去面积小于 0.1 平方米的三角形、道路标线和部分铁路构件，未命中时采用天空或地面近似。阳光可见性来自阴影贴图，玻璃尚未模拟折射和多次镜面反射。

远景楼体按建筑轮廓拉伸。相邻的 height.f32、config.json 和 terrain.png 用于周边地形，只有城市方案时用平面。街区内仍共用水平基面。立面、树冠与招牌仍有简化，当前只支持离线单帧输出。
