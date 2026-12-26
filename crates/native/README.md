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

桌面版默认通过 OpenGL 3.3 绘制交互视口。着色器或帧缓冲初始化失败时会尝试 CPU 快速取景。正式图和命令行继续使用 Rust CPU 渲染器。Linux 需要 X11 或 Wayland 以及可用的 OpenGL 驱动。省略文件时会尝试打开当前目录的 `district/city.json`，没有项目时显示新建窗口。输入框支持本机路径，也可以拖入 `city.json`。单独载入城市时优先尝试同目录的 `view.json`。打开城市后可拖入不超过 16 KiB 的机位 JSON 文件，文件名不限。新建窗口提供北京、上海、重庆、奎屯四个风格和可改的种子，每次写入独立的 `worlds/scene-…` 目录。

- 点击地图选取附近的地面道路。步行按人行道高度加 1.65 米，在沿街前后 6 米内寻找树干、路灯和电杆遮挡较少的位置。车载按正向机动车道选取机位。原生工具当前的车辆预算为零，保留交通信号和车道。移动相机和载入已有机位时不自动调整。航拍把相机抬到 102 米。
- 在画面内拖动看向，滚轮改变视场角。WASD 平移，Q 和 E 降低和升高，Shift 加速。自由移动不做物理碰撞检测。重置回到载入的机位。
- 拖动和调整光照时，OpenGL 复用网格和实例数据，按相机视野筛选实例。太阳或街区改变时更新阴影。跨区或调整半径时后台重新生成网格。交互模式从建筑立面表读取窗洞和分格，简化了窗框、店面和间接光，竖直玻璃用屏幕内可见的街景估算倒影，越出屏幕后使用环境光。软件 OpenGL 在密集街区会很慢。
- 点击“快速取景”计算可导出的 CPU 预览。点击 OpenGL 或再次操作相机回到交互视口。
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

干旱预设有地形文件且年蒸发量超过降雨量时，按两者的比值下调种植用的土壤湿度。原始城市和地形数据不变。近处树木显示按树种生成的透明叶片，沥青与铺装使用程序生成的纹理。近处树影逐片检查叶片透明度，较远的树影与次级光线使用树冠简模。树木按原型顶点的最大水平半径和附近建筑轮廓估算可用空间，窄处缩小树木，未检查外挑阳台等局部构件。靠近地面道路且树冠可能伸入车道的高树使用抬高下枝的原型。幼树、低矮绿植和斜坡上的道路还需要单独核查净空。漫反射光线最远 450 米，玻璃反射最远 850 米。次级光线略去面积小于 0.1 平方米的三角形、道路标线和部分铁路构件，未命中时采用天空或地面近似。阳光可见性来自阴影贴图，玻璃尚未模拟折射和多次镜面反射。

远景楼体按建筑轮廓拉伸。相邻的 height.f32、config.json 和 terrain.png 用于周边地形，只有城市方案时用平面。街区内仍共用水平基面。立面、树冠与招牌仍有简化，工作台支持交互取景，正式渲染仍按单帧离线计算。

## 在 Linux 无窗口验证视口

先按文首示例生成 district，然后运行以下命令。环境需支持 EGL 和桌面 OpenGL 3.3。测试在指定目录写入 live-0.png、live-6.png、cpu.png 和 street.json，使用一次性样例目录以免覆盖已有文件。

```sh
EGL_PLATFORM=surfaceless DISTRICT="$PWD/district" cargo test --release --locked -p terrain-lab --features gui street_flythrough -- --ignored --nocapture
```

默认从步行机位开始，设置 USE_VIEW=1 可从 view.json 开始。测试检查驱动错误、空白帧和移动前后图像差异，打印驱动与预热后六帧的吞吐量。统计包含等待绘制完成的时间，排除文件存储、首帧网格上传和窗口合成。

## 街景复查

在样例目录中放入要复查的 `view.json`。设置 `USE_VIEW=1` 可从文件中的机位开始运行上面的移动测试。使用下面的命令可以在同一街区内选取离目标最近的灯笼，并输出近景 `lantern.png`。这项测试需要样例区内存在装饰路灯。

```sh
FULL=1 DISTRICT="$PWD/district" cargo test --release --locked -p terrain-lab --features gui street_details -- --ignored --nocapture
```

原生街区按行道树树池的宽度门槛（人行道至少 2.4 米）整段省略地面配电杆和架空线，假定配电走地下。这个规则只影响道路配电设施，未生成地下管线模型。狭小树池用香樟替代会长出落地气生根的榕树。开放绿地保留榕树。底商招牌只占一层，远景楼房按各墙面宽度分配完整开间。
