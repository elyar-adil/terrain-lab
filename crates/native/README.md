# Terrain Lab 原生工具

在仓库根目录使用稳定版 Rust 和 Cargo。生成项目和 CPU 单帧渲染可以离线、无窗口运行。桌面工作台、实时截图和轨迹出图需要启用 `gui` 并提供 OpenGL 3.3。首次构建需要下载本地尚未缓存的依赖。

## 奎屯北京路

Windows 双击仓库根目录的 [Kuitun.cmd](../../Kuitun.cmd)，脚本会构建原生工作台，按 [奎屯配置](kuitun.json) 新建项目并播放北京路环岛镜头。按空格暂停或继续，播放结束后再按空格从头播放。按 Tab 切换沉浸视图。也可运行 `.\Kuitun.cmd crates\native\shots\kuitun-aerial.json` 打开航拍机位。每次从地图配置启动都会在 `worlds/scene-…` 生成独立项目。

要复用同一项目，运行以下命令。首次生成时使用尚不存在的目录，以后直接执行最后一行。

```sh
cargo build --release --locked -p terrain-lab --features gui
target/release/terrain-lab generate crates/native/kuitun.json kuitun-city
target/release/terrain-lab gui kuitun-city/city.json crates/native/shots/kuitun-drive.json
```

在工作台中也可选择「城市项目」→「奎屯」→「开始生成」，从内置配置的静态机位进入。把 [kuitun-drive.json](shots/kuitun-drive.json) 拖入已打开的项目即可播放。北京、上海、重庆三个选项按城市风格和可编辑的种子生成。奎屯选项使用随程序打包的地图与固定种子 284735。要试改地图或规则，可打开外部配置，保留其中 `map` 和 `treeSurvey` 相对于配置文件的路径。

工作台按空格暂停或继续，F12 保存当前窗口的应用帧缓冲截图。设置 `TERRAIN_CAPTURE_WINDOW=1` 后，载入完成会自动保存一张截图到 `render-out/scene-…/window.png`。窗口失去焦点时播放会暂停，这是为了避免后台窗口推进轨迹。

### 地图来源和估计范围

- [离线地图](maps/kuitun.json) 来自 [© OpenStreetMap contributors，ODbL 1.0](https://www.openstreetmap.org/copyright)。道路、建筑轮廓、开放空间和环岛采用以米计的局部坐标，X 向东、Z 向南、Y 向上。可用 `python scripts/kuitun.py REGION.osm NEW_MAP.json` 转换本地 OSM XML。更换区域后需重新核对坐标原点、道路编号、地标和机位。
- `streetRules` 指定部分路段的车道宽度、中央分隔带、人行道和中心线控制点。`landmarks` 中的融昌大厦、友好时尚购物中心等 11 个建筑体量参考视频和地图信息估计。缺失的层数、高度和立面由规则补全。`fillMissing` 控制空缺区域的程序补建。当前街区共用水平基面。
- [环岛树木记录](maps/kuitun-trees.json) 来自航拍和行车画面，32 条记录包含视频帧号、像素位置和估计树冠尺寸。树种未经现场确认，树根位置的不确定度为 3 至 4 米。仅有树冠证据的视频估计允许在记录误差范围和原观测区内调整树根，避开建筑和行车铺装。找不到可用根位时记录跳过原因，原始观测仍保留。其他区域的树木按规则种植。
- 地图项目保存 `city.json`、`view.json`、`map.json`、包含树木观测快照的 `config.json` 和 `provenance.json`。在来源记录中查阅道路源编号、建筑的 `source`、`estimated`、`sourceFloors`、`sourceHeight` 和补建数量。地图有轮廓的建筑也可能使用估算楼高。保留项目文件和地图署名，便于复查。

奎屯启用 `fillStreetGaps`，允许在观测树根之间补种路树。商场用 `glazedReturns` 生成沿街玻璃侧廊，`displayBowMetres` 指定屋顶显示屏中央向外弯曲的距离。

### 轨迹出图与原视频比较

[北京路轨迹](shots/kuitun-drive.json) 覆盖原片约 439 至 499 秒，包含第 13170 至 14990 帧。播放器按源帧号在关键帧间做三次 Hermite 插值，使用标定视场角、滚转和径向畸变。车载相机高度固定为 1.97 米。渲染和播放均可在没有原视频的情况下运行。

```sh
target/release/terrain-lab track kuitun-city/city.json crates/native/shots/kuitun-drive.json kuitun-sample 13500 14940 60
target/release/terrain-lab track kuitun-city/city.json crates/native/shots/kuitun-drive.json kuitun-short 13900 13960
```

最后三个参数为起始帧、结束帧和正整数步长。第一条命令每 60 帧取样，共 25 张。第二条连续导出 61 帧。省略全部三个参数会导出完整的 1,821 帧，请预留磁盘空间。每次使用新目录，里面包含以六位源帧号命名的 PNG、轨迹副本 `track.json` 和逐帧清单 `frames.json`。跳帧仍按轨迹起点推进车流。清单中的 `gpu` 汇总排除街区重新加载帧、图像回读和 PNG 编码时间。

如有对应的本地原片，安装 Python、NumPy 和 OpenCV 后，可按原始帧号对照。将命令中的 `SOURCE.mp4` 换成原片路径。脚本核对分辨率、帧率和总帧数。这一轨迹对应 1280 × 720、约 30 fps、50,731 帧的完整视频。

```sh
python scripts/video_compare.py crates/native/shots/kuitun-drive.json SOURCE.mp4 kuitun-short kuitun-report
```

要看左侧生成、右侧原片的同步视频，请安装 FFmpeg 或 Python 包 `imageio-ffmpeg`。以下命令保留两边原始分辨率，另存指定帧的无损拼图。脚本只接受连续帧。

```sh
target/release/terrain-lab track kuitun-city/city.json crates/native/shots/kuitun-drive.json kuitun-core 13720 14120 1
python scripts/drive_pair.py kuitun-core SOURCE.mp4 kuitun-pair.mp4 --still 13800 13980 14100
```

报告目录包含 `metrics.json` 和部分帧的原图、渲染、误差热图并排预览。脚本不做图像配准、缩放或曝光匹配，分别汇总全图和有遮罩时的有效区域 PSNR、亮度 SSIM。相邻帧还会比较光流。带地标的帧按拟合点和留出点报告重投影误差。模拟车流、遮挡、天气和视频压缩都会影响结果，指标仅覆盖导出的帧。

如需从已有 COLMAP 模型重新导出轨迹，另装 `pycolmap`。模型需共用一个主点居中的 `SIMPLE_RADIAL` 相机，图像文件名主干为数字源帧号。[配准参数](shots/drive-registration.json) 只适用于相匹配的重建坐标系。重新建模后应复核原点、基轴、朝向和尺度。

```sh
python scripts/camera_track.py crates/native/shots/drive-registration.json MODEL_DIR SOURCE.mp4 new-track.json
```

### 车流与摄影车间距

车流从项目同目录的 `config.json` 读取 `traffic`。省略 `count` 时按全城车道总长每 115 米约一辆估算，默认目标范围为 32 至 3,200 辆，实际出车还受可用车道和初始间距限制。奎屯示例的环岛需求半径为 250 米、权重为 10，信号初相为 35 秒，预热 108 秒。已有项目保留生成时的配置。

可选的 `traffic.tracks` 用稀疏关键帧驱动车辆。每个关键帧依次记录预热结束后的秒数、车身中心 X 和 Z 坐标（米）。奎屯配置中的出租车和白车轨迹由画面估算，遮挡和出画部分经过插值或外推，最后一个关键帧后车辆停在终点。模拟车辆不会主动避让这些车辆。删除 `tracks` 可仅使用模拟车流。

以下 PowerShell 命令手动运行默认跳过的诊断测试。它从项目读取地图和车流配置，用一次 30 Hz 全城预演比较 0 至 120 秒的 3,601 个预热时刻。可选环境变量 `KUITUN_WEIGHT` 只在本次测试中覆盖第一个需求区的权重。

```powershell
$env:DISTRICT = (Resolve-Path kuitun-city).Path
cargo test --locked -p terrain-lab --features gui --config 'profile.test.package.city-scene.opt-level=2' kuitun_drive_clearance -- --ignored --nocapture
```

测试按每款车的尺寸计算平面有向包围盒，假设摄影车长 4.6 米、宽 1.9 米，中心位于相机下方且朝向镜头前方。核对输出的 `baseline` 行，`eye_hits`、`overlaps`、`close` 分别统计镜头落进车身平面范围、两车包围盒相交、分离量小于 0.5 米的帧数。`ahead` 统计前方 7 至 60 米、左右各 4 米内有车的帧数，未判断遮挡。全段和第 13500 至 14940 帧的核心段分别计分。项目原配置出现包围盒相交时测试失败。传入 `KUITUN_WEIGHT` 比较候选权重时只输出计数。模拟车辆没有感知摄影车的机制，换路网、车流参数、轨迹或车型后应重新检查。

## 程序生成示例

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

桌面版默认通过 OpenGL 3.3 绘制交互视口。着色器或帧缓冲初始化失败时会尝试 CPU 快速取景。正式图和命令行的 `render` 使用 Rust CPU 渲染器，`live` 截取 OpenGL 视口。Linux 桌面需要 X11 或 Wayland 以及可用的 OpenGL 驱动。省略文件时会尝试打开当前目录的 `district/city.json`，没有项目时显示新建窗口。输入框支持本机路径，也可以拖入 `city.json` 或地图配置。单独载入城市时优先尝试同目录的 `view.json`。打开城市后可拖入不超过 2 MiB 的机位或轨迹 JSON。

- 点击地图选取附近的地面道路。步行在沿街前后 6 米内寻找树干、路灯和电杆遮挡较少的位置。车载按正向机动车道选取机位。可以在工作台中播放和暂停车流，CPU 导出使用项目的初始车流。移动相机和载入已有机位时不自动调整。航拍把相机抬到 102 米。
- 在画面内拖动看向，中键拖动平移，滚轮改变视场角。WASD 平移，Q 和 E 降低和升高，Shift 加速。手动移动或缩放会退出轨迹播放。自由移动不做物理碰撞检测。「重置」恢复打开项目时的机位或轨迹。
- 拖动和调整光照时，OpenGL 复用网格和实例数据，按相机视野筛选实例。太阳或街区改变时更新阴影。跨区或调整半径时后台重新生成网格。交互模式从建筑立面表读取窗洞和分格，简化了窗框、店面和间接光，竖直玻璃用屏幕内可见的街景估算倒影，越出屏幕后使用环境光。软件 OpenGL 在密集街区会很慢。
- 点击建筑或道路后可在「编辑」修改属性，Ctrl+Z 撤销，Ctrl+Y 重做。「保存副本」或 Ctrl+S 在 `worlds/scene-…` 保存项目、机位、修改记录和原城市路径。
- 使用「出图」→「渲染并保存」在后台计算 CPU 全局光照，在 `captures/scene-…` 保存项目快照和 `frame.png`。快照中的 `view.json` 记录当前机位，完整镜头序列请用 `track` 导出。

## 生成和修改

`generate` 的第三个参数是从 0 开始的聚落序号，省略时为 0。输出目录须为新目录。所有命令在标准输出写入一条 JSON，成功返回 0，常规错误返回 1 和 `{"ok":false,"error":"…"}`。使用 `--help` 查看参数。

下表列出使用地形模拟配置生成的项目文件。地图项目只支持聚落序号 0，文件见上文「地图来源和估计范围」。

| 文件 | 内容 |
| --- | --- |
| config.json | 实际使用的 SimulationConfig，包含随机种子 |
| height.f32 | 按行排列的小端 f32 高程，单位米，边长为 gridSize |
| terrain.png | 地表正射图 |
| city.json | 所选城市的 ModernCity，含原始坐标、道路、地块和建筑编号 |
| view.json | 以最高建筑附近为目标的初始视角 |

从 `beijing.json` 复制地形模拟配置。`cityProfile` 支持 auto、beijing、shanghai、chongqing、kuitun。地貌与气候独立配置，上海可用 coastal，重庆可用 hills，奎屯可用 plains 和 arid。此处的 `cityProfile: "kuitun"` 仅控制程序生成风格。要加载北京路的实际地图，请使用上面的 `crates/native/kuitun.json`。

编辑 view.json 后单独调用 `render`。eye 和 target 为城市局部米坐标，Y 向上，X、Z 来自 city.frame.to_local。sun 是指向太阳的方向向量。fov 是垂直视角，单位度，范围 15 至 110。width 和 height 各为 64 至 4096。radius 是以 target 为中心的近景裁切半径，范围 60 至 600 米。输出路径会被覆盖。

Agent 可复制 city.json，在同一目录下编辑 buildings 的 floors、heightMetres 或 footprint，再固定视角渲染不同版本。保留编号及引用关系，使用可信的生成器输出。道路拓扑修改需要同步节点、道路与车道引用。检查返回的 stats.warnings 和渲染图，尤其是坡度。统计针对近景源场景，未计入远景简模。

可用 `target/release/terrain-lab edit district/city.json PATCH.json revised-city` 将修改保存到新项目。输入城市旁需有 `view.json`。`PATCH.json` 是操作数组，格式与工作台保存的 `edits.json` 一致，使用城市内部编号。修改道路等级会按新等级重建断面和车道。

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

需要对齐参考照片时，可用 [街景标定](calibration.md) 从地面控制点估计机位、建筑位置与高度。使用 `calibrate REFERENCE.json VIEW.json` 生成机位，输入格式见 [reference.json](reference.json)。标注需由 Agent 或用户提供。

原生 OpenGL 视口与 CPU 渲染共用车牌字形和编号规则。蓝牌有七位，新能源绿牌有八位，采用京、沪、渝、新四种模拟前缀。进口道指示牌按车道连接关系从驾驶员左侧到右侧排列，包含展宽车道。双向地面主路和次干路在空间允许时设置门架或路侧牌。环岛、缺少转向信息及超过六个进口车道的路口省略这类牌面。箭头与行人标志为程序绘制的简化图形。

原生入口从整座城市的道路网络计算高架节点高度，再提取机位周围的路段。高架与地面道路的交点按合并后中心线的实际弧长计算。路网的坡度警告可能来自当前画面外。路口的轮迹来自车道连接曲线，仅影响下面的沥青。路缘排水箅沿有铺装人行道的路段分布。虚线、过街线和盲道使用米制纹理。

中文建筑使用生成时的立面表。窗洞侧壁用视差近似，外挑飘窗、阳台和商铺门洞来自几何体。橱窗用玻璃反射和室内盒投影表现纵深。室内陈设依业态近似，不能走进室内。店名、副标题、竖招和楼顶字取自同一份招牌目录。程序自带 Noto CJK 字形子集及 [SIL OFL 授权](assets/OFL.txt)。修改招牌目录后可用 Pillow 运行 `python3 scripts/native-signs.py`，修改界面文案后用 FontTools 运行 `sh scripts/native-ui.sh`。仅重建字体需要系统的 fonts-noto-cjk。

## 街区与反射

圆形近景范围保留与其相交的地块及所属建筑，包括从镜头旁一直延伸到裁切范围外的大型地块。远楼使用方案里的楼层数、立面类型和地块编号控制开间和配色。近景立面读取米制窗框、窗帘深度、玻璃类型、楼板装饰带和低层防护栏。树种分区会结合气温、湿度、海拔和海岸距离选择，年均温 18 °C 及以下的沿海地块不采用热带海岸树种组合。

OpenGL 在载入街区时用屋顶和树冠生成俯视高度图，用于估算车辆周围和画面外的反射。车漆、玻璃、轮辋和太阳能集热器使用不同的高光参数。反射简化了楼体侧面和树冠形状，无法还原树下的车辆、雨棚下的细节和透过玻璃看到的内饰。

OpenGL 近景从绿化带和树池的实际土面采样草丛，沿花坛和灌木表面增加花朵、枝叶。镜头移动时复用相邻的 2 米方块，草叶的局部遮蔽预先写入顶点颜色。满密度地被每平方米有 196 簇，每簇包含 16 片长短不同的草叶，贴近土面另有 30 片短芽和枯叶。短芽、主草层、花朵和灌木细叶的显示距离上限分别为 3.2、7、11 和 13 米，7 米以外用同一根位的简化草簇过渡到 15 米，冬季省略这些细节。远景使用基础网格和材质，CPU 渲染也不包含这些 OpenGL 专用实例。可用以下两个机位检查边缘和遮挡。

```sh
target/release/terrain-lab live kuitun-city/city.json crates/native/shots/kuitun-garden.json garden.png
target/release/terrain-lab live kuitun-city/city.json crates/native/shots/kuitun-turf.json turf.png
```

## 渲染范围

干旱预设有地形文件且年蒸发量超过降雨量时，按两者的比值下调种植用的土壤湿度。原始城市和地形数据不变。近处树木显示按树种生成的透明叶片，沥青与铺装使用程序生成的纹理。近处树影逐片检查叶片透明度，较远的树影与次级光线使用树冠简模。树木按原型顶点的最大水平半径和附近建筑轮廓估算可用空间，窄处缩小树木，未检查外挑阳台等局部构件。靠近地面道路且树冠可能伸入车道的高树使用抬高下枝的原型。幼树、低矮绿植和斜坡上的道路还需要单独核查净空。漫反射光线最远 450 米，玻璃反射最远 850 米。次级光线略去面积小于 0.1 平方米的三角形、道路标线和部分铁路构件，未命中时采用天空或地面近似。阳光可见性来自阴影贴图，玻璃尚未模拟折射和多次镜面反射。

远景楼体按建筑轮廓拉伸。相邻的 height.f32、config.json 和 terrain.png 用于周边地形，只有城市方案时用平面。街区内仍共用水平基面。立面、树冠与招牌仍有简化，工作台支持交互取景，正式渲染仍按单帧离线计算。

## 实时视口截图与性能验证

先按文首示例生成 district。以下命令使用与桌面工作台相同的 OpenGL 3.3 渲染路径。Windows 使用隐藏窗口，需要图形桌面和支持 WGL 的驱动。Linux 使用 EGL，可以预先设置 `EGL_PLATFORM=surfaceless`。

```sh
cargo build --release --locked -p terrain-lab --features gui
target/release/terrain-lab live district/city.json district/view.json live.png 60
```

`live.png` 始终保存输入机位的首帧。最后一个参数是首帧后在同一街区内移动机位的帧数，取值 0 至 10000，省略或传 0 时只截图。基准测试每 90 帧反向移动一次。标准输出的 JSON 中，`gpu` 包含驱动、分辨率、首帧耗时 `firstMs` 和首帧亮度标准差 `lumaStdDev`（8 位显示值）。指定移动帧数后还会报告以下数据。

- `fps`、`p50Ms` 和 `p95Ms` 是移动期间的平均吞吐量、帧耗时中位数和第 95 百分位。各帧计时包含等待 GPU 绘制完成的时间，排除首帧、回读、PNG 编码和窗口合成。结果反映固定街区的绘制性能，跨街区加载与完整界面交互需另测。
- `changed` 表示首尾帧是否有像素差异。`changedFraction` 表示任一颜色通道相差至少 5 级的像素占比。往返移动后构图可能接近起点，建议用 60 帧检查画面是否随相机更新。

要自动检查交通实例、驱动错误、空白帧和机位移动，选用有车辆的样例街区。以下测试会在指定目录写入 live-0.png、live-6.png、cpu.png 和 street.json，使用一次性样例目录以免覆盖已有文件。

```powershell
$env:DISTRICT = (Resolve-Path district).Path
cargo test --release --locked -p terrain-lab --features gui street_flythrough -- --ignored --nocapture
```

```sh
EGL_PLATFORM=surfaceless DISTRICT="$PWD/district" cargo test --release --locked -p terrain-lab --features gui street_flythrough -- --ignored --nocapture
```

测试默认从步行机位开始，设置 USE_VIEW=1 可从 view.json 开始。street.json 和 cpu.png 对应移动后的机位。

## 街景复查

在样例目录中放入要复查的 `view.json`。设置 `USE_VIEW=1` 可从文件中的机位开始运行上面的移动测试。使用下面的命令可以在同一街区内选取离目标最近的灯笼，并输出近景 `lantern.png`。这项测试需要样例区内存在装饰路灯。

```sh
FULL=1 DISTRICT="$PWD/district" cargo test --release --locked -p terrain-lab --features gui street_details -- --ignored --nocapture
```

原生街区按行道树树池的宽度门槛（人行道至少 2.4 米）整段省略地面配电杆和架空线，假定配电走地下。这个规则只影响道路配电设施，未生成地下管线模型。狭小树池用香樟替代会长出落地气生根的榕树。开放绿地保留榕树。底商招牌只占一层，远景楼房按各墙面宽度分配完整开间。
