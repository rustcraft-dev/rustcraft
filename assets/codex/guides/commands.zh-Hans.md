# 命令

命令在聊天中输入：按 **T**，或按 **/** 打开已经输入好斜杠的聊天栏。输入时，聊天栏会提示命令名、参数和物品名：用 **Tab** 采用一个提示，用 **Up** 和 **Down** 在提示之间移动。它已经知道有错的一行会显示服务器会怎样回答。

## 谁能使用

- **在单人游戏中**，你可以运行所有命令。
- **在服务器上**，*/list*、*/report*、*/orders* 和官方服务器的命令（*/party*、*/profile*、*/workshop*）对所有人开放。其他所有命令，包括模组添加的命令，都只供**管理员**使用；其他人会收到“你必须是管理员才能使用 /…”。要成为管理员，见[[guide:multiplayer|多人游戏]]。
- 命令的回答只发给输入它的人。

## 所有命令

- */time set <dawn|day|noon|dusk|night|midnight|hours>*：跳到时钟下一次显示该时间的时候；*/time add <hours>* 让若干小时过去。
- */give <item> <count> [player]*：把物品给你，或给指定的玩家。
- */gamemode <survival|creative|adventure|spectator>*：改变你自己的游戏模式。
- */spectator*：把你切换到旁观模式，或切回你原来的模式。
- */gamerule <rule> [true|false]*：开启或关闭世界的一条规则，或显示它的状态。
- */weather <clear|rain|thunder> [seconds]*：设置天气。
- */difficulty <peaceful|easy|normal|hard>*：设置世界的难度。
- */locate <place>*：寻找最近的生物群系、村庄、地牢、沉船、海洋奇观或洞穴群系。
- */tp <x> <y> <z>*：把你带到这些坐标；*/tp <player>* 把你带到一位玩家身边。
- */giant <titan|wyrm|behemoth> [size]*：在你面前召来一个巨人；*/giant kill* 击倒最近的一个。见[[guide:giants|巨人]]。
- */fill <x1> <y1> <z1> <x2> <y2> <z2> <block> [fill] [shape] [cells]*：用一种方块或 *air* 填满两个角之间的方框；*/undo* 和 */redo* 撤销和重做你上一次编辑。见[[guide:architect|建筑师模式]]。
- */setblock*、*/replace*、*/copy*、*/cut*、*/paste*、*/stack*、*/blueprint*：不用双手改变方块（见下面的“建造”）。
- */summon <mob> [count] [x] [y] [z] [baby|tame|still]*：召来生物；*/kill <all|hostiles|animals|items|mob|id> [radius] [tame]* 把它们移除（见下面的“生物”）。
- */effect*、*/heal*、*/clear*、*/enchant*、*/spawnpoint*：作用于你或一位玩家（见下面的“玩家”）。
- */explode*、*/lightning*、*/sound*、*/title*：用来表演（见下文）。
- */find <block> [radius]*：告诉你某种方块最近的位置，最远 128 格；*/seed* 告诉你世界的种子。
- */agent <on|off>*：在单人游戏中，让你电脑上的一个程序，比如 Claude Code 这样的 AI 智能体，在你玩的时候以你的身份在你的世界里行动：查看你在哪里、读取方块、建造、运行命令、在聊天中发言。它的每次建造都是一次编辑，*/undo* 可以撤回。在你开启之前一直关闭；*/agent off* 或离开世界会关闭它。
- */claude <message>*：在你自己的世界里和 Claude 说话，它会和你一起建造，陪你玩，或在你要求时接手操控你的角色；单独输入 */claude* 会打开它的对话。你的电脑上需要有 Claude Code。见[[guide:claude|Claude]]。
- */list*：列出在线玩家的名字。对所有人开放。
- */report <player> <reason>*：向官方服务器的管理团队举报一位玩家。对所有人开放。
- */bug [出了什么问题]*：为之后查找问题的人保留电脑所知的、你刚看到的错误：最后一分钟的录像，以及服务器一侧（单人游戏中就是你自己的）从打开以来的整局游戏，可以一步步重演。保存在游戏文件夹的 *bug-reports/* 中，不会发送到任何地方。对所有人开放。
- */op <player>*、*/deop <player>*：让一位玩家成为管理员，或取消管理员身份。
- */kick <player> [reason]*：断开一位玩家的连接。
- */ban <player> [reason]*、*/pardon <player>*：封禁一位玩家，或解除封禁。
- */track lay <layout>*、*/track lift [all]*、*/track list*：铺设一条铁轨、拆除它或列出所有铁轨；*/train spawn <car>*、*/train remove*、*/train list*：在最近的铁轨上放一节车厢、移除它或列出所有火车。见[[guide:trains|火车]]。
- */whitelist <on|off|list>*、*/whitelist <add|remove> <player>*：管理白名单。
- */transfer <player> <host:port>*：把一位玩家送到另一个服务器。
- */vehicle <spawn|save|anchor|remove|list> [name]*：在你面前用蓝图放出一辆载具，把最近的载具存为蓝图，固定或解开它，移除它，或列出所有载具。见[[guide:vehicles|载具]]。
- */station list*、*/station tp <station>*、*/station found <name> <low|polar|fixed>*、*/station unlink <station>*：列出轨道空间站，把你带到其中一座，建立一座，或解开它的天丝。见[[guide:orbital-stations|轨道空间站]]。
- */disaster <tornado|eruption|tsunami> [power] [distance] [seconds]*、*/disaster stop*、*/disaster list*：召来一场灾害、停止它，或告诉你正在肆虐的灾害。见[[guide:disasters|灾害]]。
- */orders*、*/orders take <number>*、*/orders drop <number>*：离你最近的村庄告示板上的订单。对所有人开放。见[[guide:trading|交易]]。
- */reload*：重新读取内容文件：方块、物品、配方、生物。
- */packs*：游戏的内容包、世界启用了哪些、它们的版本和它们模组的状态；*/modules*：世界启用和关闭的官方模块，以及它的体验。
- */savemap <name> <x1> <y1> <z1> <x2> <y2> <z2>*：把两个角之间的方框写成一张保存的地图，放在游戏文件夹的 *saved_maps/* 里，供内容包附带。
- */party*、*/profile*、*/workshop*：在官方服务器上（见下文）。

*<尖括号>* 里的词是必填的；*[reason]* 可以省略。*a|b* 表示从这些词中选一个。

## /give

- */give oak_log 64*
- */give iron_ingot 10*
- */give diamond_sword 1*

数量是必填的，必须是大于 0 的整数。物品会给你，也就是输入命令的玩家，或给你在后面写出的玩家：*/give oak_log 64 Alice*。放不进物品栏的东西会掉在你脚下，最多再掉 36 组；超出的部分会丢失，回答会告诉你丢了多少。

### 物品名

物品名就是它的英文名，全部小写，用下划线代替空格：[[OakLog]]是 *oak_log*，[[IronIngot]]是 *iron_ingot*。大小写无所谓，*OakLog* 也可以。输入时聊天栏会提示名称。

有几个物品的命令名和你看到的名字不一样：

{{table commands.renamed | 物品 | 命令名}}

所有物品都在[[page:items|物品页面]]上。

## /time

*/time set day*（或 *noon*）跳到下一个正午，*/time set night*（或 *midnight*）跳到下一个午夜，*dawn* 和 *dusk* 跳到 6 点和 18 点；数字表示一天中的某个小时：*/time set 7.5*。*/time add 3* 让三个小时过去。时间以你所站的地方为准：在球形世界里，每个地方都有自己的时间（见[[guide:weather|昼夜与天气]]）。时钟永远不会倒退，在服务器上时间对所有人都会改变。

## /weather

*/weather clear*、*/weather rain* 或 */weather thunder* 开始这种天气，持续它自然会持续的时间，或者你指定的秒数（*/weather rain 600*），然后天气循环照常继续。它作用于整个世界。

## /gamemode

*/gamemode creative*、*/gamemode survival* 或 */gamemode adventure* 只改变你自己的游戏模式。大小写无所谓。飞行时离开创造模式会让你落地。*/spectator* 把你切换到旁观模式，在这个模式下你可以隐身穿过方块，什么都碰不到；再输入一次，就会恢复你原来的模式。见[[guide:game-modes|游戏模式]]。

## /gamerule

*/gamerule hunger false* 关闭世界的一条规则，*true* 重新开启；*/gamerule hunger* 显示它的状态。在新世界中，除了 *keep_inventory* 之外的所有规则都是开启的，除非它的“规则”面板另有设置，世界保存时也会保存它们。

- *hunger*：食物值会下降。关闭时它保持满值。
- *natural_regen*：生命值会自己恢复。关闭时只有药水能治疗。
- *fall_damage*：摔落会受伤。
- *mob_spawning*：生物会自己出现。关闭时只有刷怪蛋能召来它们。
- *item_drops*：被破坏或被杀死的东西会掉落物品，死去的玩家会掉落他们的物品。关闭时什么都不掉，死去的玩家保留物品栏。
- *keep_inventory*：默认关闭。开启时，死去的玩家保留物品栏和经验；被破坏或被杀死的东西仍然会掉落：*/gamerule keep_inventory true*。
- *daylight_cycle*：时间会流逝。关闭时一天中的时间静止不动。
- *weather*：天气会自己变化。关闭时它保持原样。
- *pvp*：玩家可以互相伤害。
- *combat*：玩家如何用武器战斗，*crossed*（刀光交错，默认）或 *classic*（经典）：*/gamerule combat classic*。经典规则保留旧的玩法：仓促的攻击、跳跃暴击、每次命中后片刻的无敌时间，以及能击落盾牌的斧头。
- *derailing*：在弯道上开得太快的火车会离开它的[[guide:trains|铁轨]]，并撞坏它遇到的东西。关闭时它会留在轨道上。

每类动作一条规则，官方网络的游戏会为自己设置这些规则（跑酷赛道上不能攀上，竞技场上被打飞的玩家不会被任何东西救回）：

- *sliding*：滑铲、滑铲中的跳远和翻滚。关闭时滑铲 / 翻滚键没有作用，重重落地会立刻受伤。
- *mantling*：可以攀上一到两格高的边缘。关闭时边缘会挡住你。
- *wall_kicking*：在空中贴墙跳跃可以蹬墙跳。
- *gliding*：翅膀可以展开。关闭时翅膀不会展开，滑翔中的翅膀会收起。
- *flapping*：翅膀的能力：振翅、[[StormWings]]的冲刺、[[VeilWings]]的悬停，以及骑乘的双足飞龙的振翅。关闭时翅膀只能滑翔，双足飞龙会滑翔落下。
- *grappling*：链式抓钩或光索的钩子可以钩住。关闭时钩子不会抛出，已经放出的链子会松开。
- *ziplining*：玩家可以挂在滑索上。关闭时抓不住缆绳，正在滑行的人会松手。
- *bouncing*：弹跳蘑菇会把你弹回空中。关闭时它们的伞盖只能接住你的下落。
- *blinking*：以太符文（以太步、升柱和以太桥）。关闭时不能施放任何符文；已经施放的光柱或光桥会照常持续到结束。
- *climbing*：[[IceAxe]]能扎进墙里。关闭时它们扎不进去，正在攀爬的人会松手。
- *air_jumping*：[[GustAnklet]]能在空中再跳一次。关闭时在空中按跳跃没有作用。
- *rocketing*：在空中按住跳跃时[[RocketBoots]]会推进。关闭时它们推不动任何东西。
- *slow_falling*：按住跳跃时[[DownCape]]能减缓下落。关闭时它什么也接不住。
- *charged_jumping*：在地面按住潜行时[[SpringSoles]]能为跳跃蓄力，并让弹跳更高。关闭时就只是普通跳跃。
- *slamming*：在空中按潜行时[[AnvilHeels]]会重砸下去。关闭时不会。
- *gusting*：按饰品键时[[GustBellows]]会吹出疾风。关闭时它们什么也吹不出来。
- *dashing*：按饰品键时[[DashBracer]]会冲刺。关闭时不会。
- *jetpacking*：在重量轻的地方[[Jetpack]]会推进和刹车。关闭时它推不动任何东西。
- *magnetising*：[[MagneticBoots]]会把你吸在你飘过去碰到的东西上。关闭时它们什么也吸不住，并会松开。
- *auto_stepping*：使用触屏操作时，你不用跳就能走上一格。关闭时你需要跳。
- *finger_aiming*：使用触屏操作时，可以用手指瞄准方块。关闭时所有人都用准星瞄准。

## /difficulty

*/difficulty peaceful*、*easy*、*normal* 或 *hard* 设置世界的难度。和平难度会在下一刻移除所有敌对生物。难度如何改变敌对生物的伤害，见[[guide:combat|战斗页面]]。

## /locate

*/locate* 寻找离你最近的某种地点，并回答它的坐标和距离，比如“最近的村庄在 412 -880，距离 976 格”。搜索可能需要一点时间；完成后才会回答。

| 命令 | 寻找 | 给出的坐标 |
|---|---|---|
| */locate biome <biome>* | 4096 格内的生物群系 | 它的一列（X 和 Z） |
| */locate village* | 4096 格内的村庄 | 它的中心（X 和 Z） |
| */locate ruin* | 2048 格内的废墟 | 它的门（X、Y 和 Z） |
| */locate crypt* | 2048 格内的墓穴 | 它的门（X、Y 和 Z） |
| */locate sanctuary* | 2048 格内的圣所 | 它的门（X、Y 和 Z） |
| */locate temple* | 4096 格内的埋藏神殿 | 它的入口（X、Y 和 Z） |
| */locate fortress* | 4096 格内的陷落要塞 | 它的入口（X、Y 和 Z） |
| */locate sunken_city* | 4096 格内的沉没之城 | 它的入口（X、Y 和 Z） |
| */locate shipwreck* | 2048 格内的沉船 | 它的箱子（X、Y 和 Z） |
| */locate drowned_town* | 4096 格内的水下小镇 | 它的位置（X、Y 和 Z） |
| */locate ship_graveyard* | 4096 格内的船只坟场 | 它的位置（X、Y 和 Z） |
| */locate blue_hole* | 4096 格内的蓝洞 | 它的位置（X、Y 和 Z） |
| */locate barrier_reef* | 4096 格内的堡礁 | 它的位置（X、Y 和 Z） |
| */locate sargasso_sea* | 4096 格内的马尾藻海 | 它的位置（X、Y 和 Z） |
| */locate lush_caves* | 2048 格内的繁茂洞穴 | 其中的一个点（X、Y 和 Z） |
| */locate crystal_caves* | 2048 格内的水晶洞穴 | 其中的一个点（X、Y 和 Z） |
| */locate basalt_galleries* | 2048 格内的玄武岩长廊 | 其中的一个点（X、Y 和 Z） |
| */locate limestone_halls* | 2048 格内的石灰岩大厅 | 其中的一个点（X、Y 和 Z） |
| */locate glowworm_grottoes* | 2048 格内的发光虫洞窟 | 其中的一个点（X、Y 和 Z） |

- 繁茂洞穴、水晶洞穴和玄武岩长廊只存在于深层世界。
- 创建时没有村庄或地牢的世界会回答说它没有。
- 海洋奇观只存在于有新海洋的世界。见[[guide:seas|海洋与岛屿]]。
- 村庄和地牢里有什么，见[[guide:structures|建筑]]。

### 生物群系键名

*/locate biome* 接受生物群系的键名，比如 */locate biome jungle*。模组添加的生物群系要带上它的命名空间，比如 *mymod:name*；基础游戏的也可以写成 *rustcraft:jungle*。

{{table commands.biomes | 生物群系 | 键名}}

## /tp

*/tp 412 70 -880* 把你带到那里，你的脚在高度 70：整数的 X 或 Z 表示那一格的中间。写成 *~* 的坐标表示你所在的位置，*~10* 或 *~-10* 表示离它若干格：*/tp ~ ~50 ~* 把你抬高 50 格。选一个高于地面的高度，否则你会落在地里面；*/locate* 回答的坐标是个不错的起点。

*/tp Alice* 把你带到 Alice 所站的地方，如果她在墙上行走，也会把你带到墙上；带空格的名字要放在引号里：*/tp "Bad Guy"*。

## 建造

这些命令像[[guide:architect|建筑师模式]]一样改变方块，但不需要它的工具：每条命令都是一次编辑，*/undo* 可以撤回。坐标可以像 */tp* 一样写成 *~*。

- */fill 0 64 0 10 70 10 stone hollow*：在方块之后，按这个顺序，每项都可选：填充的格子（*solid*、*hollow*、*walls*、*outline*）、形状（*cuboid*、*cylinder*、*sphere*）和可以改变的格子（*all*，*empty* 表示空的格子，*blocks* 表示有东西的格子）。
- */setblock ~ ~ ~5 oak_door@south*：放置一个方块；门或床会完整放下。
- */replace 0 64 0 10 70 10 stone glass*：把方框里某种方块全部换成另一种；两边都可以用 *air*。
- */copy 0 64 0 10 70 10*，然后 */paste 40 64 0 90 skip_air*：复制一个方框，然后把它的最低角放在那里，旋转 90、180 或 270 度，如果你写了 *skip_air*，就跳过它的空格子。*/cut* 先复制，再清空。
- */stack 0 64 0 10 70 10 east 3*：把一个方框朝 *north*、*south*、*east*、*west*、*up* 或 *down* 重复三次。
- */blueprint save hut 0 64 0 10 70 10* 把一个方框保存到你的游戏文件夹里，*/blueprint load hut* 复制它，准备在任何世界里 */paste*，*/blueprint list* 列出它们的名字。

方块的名字和 */give* 里一样，如果有朝向，就在 *@* 后面写上：*oak_stairs@north*。用逗号分隔的几个方块会混合起来：*stone,stone,cobblestone* 表示三分之二是石头。

## 生物

- */summon sheep*：在你瞄准的地方，或你正前方，召来一只绵羊。*/summon wolf 3 ~ ~ ~10 tame*：在南边十格处召来三只驯服的狼。*baby* 让它是幼年的，*still* 让它待在原地不动。一次最多 64 个；首领有自己的出现方式，巨人则用 */giant*。
- */kill hostiles*：移除 64 格内或你给出的半径内的敌对生物：*/kill sheep 20*。*items* 清除地上的东西。首领、有人骑着的坐骑和驯服的生物会留下，回答会告诉你有多少被放过以及原因。要连你自己驯服的生物一起移除，写出它们的种类并加上 *tame*：*/kill wolf 8 tame*。其他玩家的驯服生物总会留下。写出一个生物的 id（Claude 能读到它），就只移除那一个。

## 玩家

- */effect swiftness 60 2*：效果、秒数、等级，如果不是给你自己，再加上一位玩家：*/effect swiftness 60 2 Alice*。*/effect clear* 结束所有效果。
- */heal*：恢复全部生命值和食物值。
- */clear dirt*：从你身上拿走一种物品，*/clear all* 拿走除了你穿戴的饰品以外的一切。
- */enchant sharpness 3*：给你手里的物品附魔，如果不写等级，就用它的最高等级。
- */spawnpoint*：你死后会回到这里，直到你在床上睡觉为止；*/spawnpoint 0 64 0* 设在另一个地方。

## 用来表演

- */explode ~ ~ ~20 6*：在那里引发一次这个威力的爆炸，4 相当于一个 TNT，最多 12。*/undo* 修复不了它。
- */lightning ~10 ~*：劈中一列中最高的方块。
- */sound mob/sheep/cry1*：为你周围的玩家播放一个声音，如果你愿意，可以加上 0 到 4 的音量。
- */title The gates open | at midnight*：在所有人的屏幕上显示一个标题，*|* 之后是标题下方的一行字。

## 在官方服务器上

这些命令对所有人开放，只在官方服务器上有效。

- */party invite Alex*：邀请 Alex 加入你的队伍；Alex 用 */party accept* 回应。发出邀请的人是队长：队长进入传送门时，整个队伍会去同一场游戏。*/party list* 显示队伍，*/party leave* 离开队伍，队长可以用 */party kick* 踢出成员。
- */profile*：打开你的资料：你的等级、你的碎晶和你的纪录。
- */workshop*：打开装扮的工坊；*/workshop buy <cosmetic>*、*/workshop equip <cosmetic>* 和 */workshop unequip <kind>* 可以在聊天中做同样的事。

## /list

*/list* 按字母顺序回答在线的玩家：“2 名玩家在线：Alex, Steve”。任何人都可以运行它。

## /report

在官方服务器上，*/report Alex insults in the chat* 会把一份关于 Alex 的举报发给管理团队，Alex 必须在线；理由是必填的，最多 200 个字符。任何人都可以运行它，每小时几次。在其他地方，它会回答说只在官方服务器上可用。在所有服务器上，聊天栏每 10 秒最多接受一位玩家的 5 条消息。

## 管理员命令

这些命令管理谁可以在专用服务器上游戏。

- */op Alex*、*/deop Alex*：让 Alex 成为管理员，或取消管理员身份。
- */kick Alex too loud*：断开 Alex 的连接，Alex 会看到“你被踢出了服务器：too loud”。
- */ban Alex griefing*：断开 Alex 的连接，并从此拒绝其加入，附上理由。*/pardon Alex* 解除封禁。
- */whitelist on* 和 */whitelist off*：开启时，只有白名单上的玩家和管理员可以加入。*/whitelist add Alex*、*/whitelist remove Alex* 和 */whitelist list* 用来管理它。

比较名字时不区分大小写。除了 */kick* 之外，玩家不需要在线。带空格的名字要放在引号里：*/ban "Bad Guy"*。在领域中，成员改为在“领域”标签页中管理，只有 */kick* 有效。
