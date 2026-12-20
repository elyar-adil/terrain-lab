# Terrain Lab 原生工具

面向 Agent 的 Rust 命令行，另提供可选的原生桌面工作台。在仓库根目录用稳定版 Rust 编译，运行时不需要浏览器、Node、Tauri、Unreal、显卡或网络。命令行可无窗口运行。

```sh
cargo build --release --locked -p terrain-lab
target/release/terrain-lab generate crates/native/beijing.json district 0
target/release/terrain-lab render district/city.json district/view.json preview.png
```

## 桌面工作台

```sh
cargo build --release --locked -p terrain-lab --features gui
target/release/terrain-lab gui
target/release/terrain-lab gui district/city.json district/view.json
```

桌面版用 egui 和 OpenGL 显示窗口，场景渲染仍由同一套 Rust CPU 代码完成。Linux 需要 X11 或 Wayland 以及可用的 OpenGL 驱动。省略文件时会尝试打开当前目录的 `district/city.json`，没有项目时显示新建窗口。输入框支持本机路径，也可以拖入 `city.json`。单独载入城市时优先尝试同目录的 `view.json`。打开城市后可拖入不超过 16 KiB 的机位 JSON 文件，文件名不限。新建窗口提供北京、上海、重庆、奎屯四个风格和可改的种子，每次写入独立的 `worlds/scene-…` 目录。

- 点击地图选取附近的地面道路。步行按人行道高度加 1.65 米，车载按正向机动车道选取机位，沿车道切线在前后 12 米内检查车辆间距，尽量避开其他车辆。移动相机和载入已有机位时不自动调整。航拍把相机抬到 102 米。
- 在画面内拖动看向，滚轮改变视场角。WASD 平移，Q 和 E 降低和升高，Shift 加速。自由移动不做物理碰撞检测。重置回到载入的机位。
- 调整曝光、太阳高度、方位和近景半径时，后台合并相机请求。快速取景缓存附近几何体，使用简化环境光和低分辨率阴影。换街区时要重新生成网格。速度取决于 CPU 和街区复杂度。
- 使用“渲染当前机位”计算正式图。选择宽度时保持当前宽高比。全局光照会在后台计算，完成后可以切换机位。分辨率、样本数和反弹次数只影响正式图。
- 导出会在当前目录下新建 `captures/scene-…`，包含原城市路径 `source.txt`、机位 `view.json` 和 `preview.png` 或 `frame.png`。命令行的 `render` 总是计算正式图。要做对照，请先完成正式渲染再导出，并保留相同的城市、周围地形文件和程序版本。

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
| exposure | 0 | 相机曝光补偿，范围 −4 至 +4 EV。每增加 1 EV，色调映射前的线性光量翻倍。 |
| bounces | 2 | 允许 0 到 4 次漫反射反弹。0 保留直接日照、天空可见性和玻璃反射，适合做同机位对照。 |
| samples | 1 | 每个子像素 1 到 32 条漫反射路径。提高到 4 或 8 可减轻阴影噪点，会增加 CPU 时间。 |

示例机位需要与城市局部坐标对应。先用 generate 生成的 view.json，保持 eye、target、sun 和分辨率不变，只调整 bounces。render 的 JSON 返回值包含实际采用的 bounces 和 samples。

原生 CPU 光栅器先计算可见表面、材质和太阳阴影。间接光使用世界空间三角形加速结构（BVH）追踪余弦加权路径，在每次命中时累积直射光并按表面颜色衰减。天空可见性取决于几何遮挡，镜头外的建筑也能参与光照。玻璃与水面单独追踪一次镜面反射，按菲涅耳近似混合。路面、车漆、水面与屋顶使用 GGX 微表面模型计算太阳高光。降噪依据法线与平面距离过滤辐照度，保留直接阴影及材质细节。小于等于 210 万像素时每像素使用 2×2 超采样。

## 近景与材质

原生入口从整座城市的道路网络计算高架节点高度，再提取机位周围的路段。高架与地面道路的交点按合并后中心线的实际弧长计算。路网的坡度警告可能来自当前画面外。路口的轮迹来自车道连接曲线，仅影响下面的沥青。路缘排水箅沿有铺装人行道的路段分布。虚线、过街线和盲道使用米制纹理。

中文建筑使用生成时的立面表。窗洞侧壁用视差近似，外挑飘窗、阳台和商铺门洞来自几何体。橱窗用玻璃反射和室内盒投影表现纵深。室内陈设依业态近似，不能走进室内。店名、副标题、竖招和楼顶字取自同一份招牌目录。程序自带 Noto CJK 字形子集及 [SIL OFL 授权](assets/OFL.txt)。修改招牌目录后可用 Pillow 运行 `python3 scripts/native-signs.py`，修改界面文案后用 FontTools 运行 `sh scripts/native-ui.sh`。仅重建字体需要系统的 fonts-noto-cjk。

## 渲染范围

干旱预设有地形文件且年蒸发量超过降雨量时，按两者的比值下调种植用的土壤湿度。原始城市和地形数据不变。近处树木显示按树种生成的透明叶片，沥青与铺装使用程序生成的纹理。次级光线与阴影使用树冠简模。漫反射光线最远 450 米，玻璃反射最远 850 米。次级光线略去面积小于 0.1 平方米的三角形、道路标线和部分铁路构件，未命中时采用天空或地面近似。阳光可见性来自阴影贴图，玻璃尚未模拟折射和多次镜面反射。

远景楼体按建筑轮廓拉伸。相邻的 height.f32、config.json 和 terrain.png 用于周边地形，只有城市方案时用平面。街区内仍共用水平基面。立面、树冠与招牌仍有简化，工作台支持交互取景，正式渲染仍按单帧离线计算。
