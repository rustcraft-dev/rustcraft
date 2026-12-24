# 命令

命令在聊天中輸入：按 **T**，或按 **/** 開啟已經輸入好斜槓的聊天欄。輸入時，聊天欄會提示命令名、引數和物品名：用 **Tab** 採用一個提示，用 **Up** 和 **Down** 在提示之間移動。它已經知道有錯的一行會顯示伺服器會怎樣回答。

## 誰能使用

- **在單人遊戲中**，你可以執行所有命令。
- **在伺服器上**，*/list*、*/report*、*/orders* 和官方伺服器的命令（*/party*、*/profile*、*/workshop*）對所有人開放。其他所有命令，包括模組新增的命令，都只供**管理員**使用；其他人會收到“你必須是管理員才能使用 /…”。要成為管理員，見[[guide:multiplayer|多人遊戲]]。
- 命令的回答只發給輸入它的人。

## 所有命令

- */time set <dawn|day|noon|dusk|night|midnight|hours>*：跳到時鐘下一次顯示該時間的時候；*/time add <hours>* 讓若干小時過去。
- */give <item> <count> [player]*：把物品給你，或給指定的玩家。
- */gamemode <survival|creative|adventure|spectator>*：改變你自己的遊戲模式。
- */spectator*：把你切換到旁觀模式，或切回你原來的模式。
- */gamerule <rule> [true|false]*：開啟或關閉世界的一條規則，或顯示它的狀態。
- */weather <clear|rain|thunder> [seconds]*：設定天氣。
- */difficulty <peaceful|easy|normal|hard>*：設定世界的難度。
- */locate <place>*：尋找最近的生物群系、村莊、地牢、沉船、海洋奇觀或洞穴群系。
- */tp <x> <y> <z>*：把你帶到這些座標；*/tp <player>* 把你帶到一位玩家身邊。
- */giant <titan|wyrm|behemoth> [size]*：在你面前召來一個巨人；*/giant kill* 擊倒最近的一個。見[[guide:giants|巨人]]。
- */fill <x1> <y1> <z1> <x2> <y2> <z2> <block> [fill] [shape] [cells]*：用一種方塊或 *air* 填滿兩個角之間的方框；*/undo* 和 */redo* 撤銷和重做你上一次編輯。見[[guide:architect|建築師模式]]。
- */setblock*、*/replace*、*/copy*、*/cut*、*/paste*、*/stack*、*/blueprint*：不用雙手改變方塊（見下面的“建造”）。
- */summon <mob> [count] [x] [y] [z] [baby|tame|still]*：召來生物；*/kill <all|hostiles|animals|items|mob|id> [radius] [tame]* 把它們移除（見下面的“生物”）。
- */effect*、*/heal*、*/clear*、*/enchant*、*/spawnpoint*：作用於你或一位玩家（見下面的“玩家”）。
- */explode*、*/lightning*、*/sound*、*/title*：用來表演（見下文）。
- */find <block> [radius]*：告訴你某種方塊最近的位置，最遠 128 格；*/seed* 告訴你世界的種子。
- */agent <on|off>*：在單人遊戲中，讓你電腦上的一個程式，比如 Claude Code 這樣的 AI 智慧體，在你玩的時候以你的身份在你的世界裡行動：檢視你在哪裡、讀取方塊、建造、執行命令、在聊天中發言。它的每次建造都是一次編輯，*/undo* 可以撤回。在你開啟之前一直關閉；*/agent off* 或離開世界會關閉它。
- */claude <message>*：在你自己的世界裡和 Claude 說話，它會和你一起建造，陪你玩，或在你要求時接手操控你的角色；單獨輸入 */claude* 會開啟它的對話。你的電腦上需要有 Claude Code。見[[guide:claude|Claude]]。
- */list*：列出線上玩家的名字。對所有人開放。
- */report <player> <reason>*：向官方伺服器的管理團隊舉報一位玩家。對所有人開放。
- */bug [出了什麼問題]*：為之後查找問題的人保留電腦所知的、你剛看到的錯誤：最後一分鐘的錄影，以及伺服器一側（單人遊戲中就是你自己的）從開啟以來的整局遊戲，可以一步步重演。儲存在遊戲資料夾的 *bug-reports/* 中，不會傳送到任何地方。對所有人開放。
- */op <player>*、*/deop <player>*：讓一位玩家成為管理員，或取消管理員身份。
- */kick <player> [reason]*：斷開一位玩家的連線。
- */ban <player> [reason]*、*/pardon <player>*：封禁一位玩家，或解除封禁。
- */track lay <layout>*、*/track lift [all]*、*/track list*：鋪設一條鐵軌、拆除它或列出所有鐵軌；*/train spawn <car>*、*/train remove*、*/train list*：在最近的鐵軌上放一節車廂、移除它或列出所有火車。見[[guide:trains|火車]]。
- */whitelist <on|off|list>*、*/whitelist <add|remove> <player>*：管理白名單。
- */transfer <player> <host:port>*：把一位玩家送到另一個伺服器。
- */vehicle <spawn|save|anchor|remove|list> [name]*：在你面前用藍圖放出一輛載具，把最近的載具存為藍圖，固定或解開它，移除它，或列出所有載具。見[[guide:vehicles|載具]]。
- */station list*、*/station tp <station>*、*/station found <name> <low|polar|fixed>*、*/station unlink <station>*：列出軌道空間站，把你帶到其中一座，建立一座，或解開它的天絲。見[[guide:orbital-stations|軌道空間站]]。
- */disaster <tornado|eruption|tsunami> [power] [distance] [seconds]*、*/disaster stop*、*/disaster list*：召來一場災害、停止它，或告訴你正在肆虐的災害。見[[guide:disasters|災害]]。
- */orders*、*/orders take <number>*、*/orders drop <number>*：離你最近的村莊告示板上的訂單。對所有人開放。見[[guide:trading|交易]]。
- */reload*：重新讀取內容檔案：方塊、物品、配方、生物。
- */packs*：遊戲的內容包、世界啟用了哪些、它們的版本和它們模組的狀態；*/modules*：世界啟用和關閉的官方模組，以及它的體驗。
- */savemap <name> <x1> <y1> <z1> <x2> <y2> <z2>*：把兩個角之間的方框寫成一張儲存的地圖，放在遊戲資料夾的 *saved_maps/* 裡，供內容包附帶。
- */party*、*/profile*、*/workshop*：在官方伺服器上（見下文）。

*<尖括號>* 裡的詞是必填的；*[reason]* 可以省略。*a|b* 表示從這些詞中選一個。

## /give

- */give oak_log 64*
- */give iron_ingot 10*
- */give diamond_sword 1*

數量是必填的，必須是大於 0 的整數。物品會給你，也就是輸入命令的玩家，或給你在後面寫出的玩家：*/give oak_log 64 Alice*。放不進物品欄的東西會掉在你腳下，最多再掉 36 組；超出的部分會丟失，回答會告訴你丟了多少。

### 物品名

物品名就是它的英文名，全部小寫，用下劃線代替空格：[[OakLog]]是 *oak_log*，[[IronIngot]]是 *iron_ingot*。大小寫無所謂，*OakLog* 也可以。輸入時聊天欄會提示名稱。

有幾個物品的命令名和你看到的名字不一樣：

{{table commands.renamed | 物品 | 命令名}}

所有物品都在[[page:items|物品頁面]]上。

## /time

*/time set day*（或 *noon*）跳到下一個正午，*/time set night*（或 *midnight*）跳到下一個午夜，*dawn* 和 *dusk* 跳到 6 點和 18 點；數字表示一天中的某個小時：*/time set 7.5*。*/time add 3* 讓三個小時過去。時間以你所站的地方為準：在球形世界裡，每個地方都有自己的時間（見[[guide:weather|晝夜與天氣]]）。時鐘永遠不會倒退，在伺服器上時間對所有人都會改變。

## /weather

*/weather clear*、*/weather rain* 或 */weather thunder* 開始這種天氣，持續它自然會持續的時間，或者你指定的秒數（*/weather rain 600*），然後天氣迴圈照常繼續。它作用於整個世界。

## /gamemode

*/gamemode creative*、*/gamemode survival* 或 */gamemode adventure* 只改變你自己的遊戲模式。大小寫無所謂。飛行時離開創造模式會讓你落地。*/spectator* 把你切換到旁觀模式，在這個模式下你可以隱身穿過方塊，什麼都碰不到；再輸入一次，就會恢復你原來的模式。見[[guide:game-modes|遊戲模式]]。

## /gamerule

*/gamerule hunger false* 關閉世界的一條規則，*true* 重新開啟；*/gamerule hunger* 顯示它的狀態。在新世界中，除了 *keep_inventory* 之外的所有規則都是開啟的，除非它的“規則”面板另有設定，世界儲存時也會儲存它們。

- *hunger*：食物值會下降。關閉時它保持滿值。
- *natural_regen*：生命值會自己恢復。關閉時只有藥水能治療。
- *fall_damage*：摔落會受傷。
- *mob_spawning*：生物會自己出現。關閉時只有刷怪蛋能召來它們。
- *item_drops*：被破壞或被殺死的東西會掉落物品，死去的玩家會掉落他們的物品。關閉時什麼都不掉，死去的玩家保留物品欄。
- *keep_inventory*：預設關閉。開啟時，死去的玩家保留物品欄和經驗；被破壞或被殺死的東西仍然會掉落：*/gamerule keep_inventory true*。
- *daylight_cycle*：時間會流逝。關閉時一天中的時間靜止不動。
- *weather*：天氣會自己變化。關閉時它保持原樣。
- *pvp*：玩家可以互相傷害。
- *combat*：玩家如何用武器戰鬥，*crossed*（刀光交錯，預設）或 *classic*（經典）：*/gamerule combat classic*。經典規則保留舊的玩法：倉促的攻擊、跳躍暴擊、每次命中後片刻的無敵時間，以及能擊落盾牌的斧頭。
- *derailing*：在彎道上開得太快的火車會離開它的[[guide:trains|鐵軌]]，並撞壞它遇到的東西。關閉時它會留在軌道上。

每類動作一條規則，官方網路的遊戲會為自己設定這些規則（跑酷賽道上不能攀上，競技場上被打飛的玩家不會被任何東西救回）：

- *sliding*：滑鏟、滑鏟中的跳遠和翻滾。關閉時滑鏟 / 翻滾鍵沒有作用，重重落地會立刻受傷。
- *mantling*：可以攀上一到兩格高的邊緣。關閉時邊緣會擋住你。
- *wall_kicking*：在空中貼牆跳躍可以蹬牆跳。
- *gliding*：翅膀可以展開。關閉時翅膀不會展開，滑翔中的翅膀會收起。
- *flapping*：翅膀的能力：振翅、[[StormWings]]的衝刺、[[VeilWings]]的懸停，以及騎乘的雙足飛龍的振翅。關閉時翅膀只能滑翔，雙足飛龍會滑翔落下。
- *grappling*：鏈式抓鉤或光索的鉤子可以鉤住。關閉時鉤子不會丟擲，已經放出的鏈子會鬆開。
- *ziplining*：玩家可以掛在滑索上。關閉時抓不住纜繩，正在滑行的人會鬆手。
- *bouncing*：彈跳蘑菇會把你彈回空中。關閉時它們的傘蓋只能接住你的下落。
- *blinking*：以太符文（以太步、升柱和以太橋）。關閉時不能施放任何符文；已經施放的光柱或光橋會照常持續到結束。
- *climbing*：[[IceAxe]]能扎進牆裡。關閉時它們扎不進去，正在攀爬的人會鬆手。
- *air_jumping*：[[GustAnklet]]能在空中再跳一次。關閉時在空中按跳躍沒有作用。
- *rocketing*：在空中按住跳躍時[[RocketBoots]]會推進。關閉時它們推不動任何東西。
- *slow_falling*：按住跳躍時[[DownCape]]能減緩下落。關閉時它什麼也接不住。
- *charged_jumping*：在地面按住潛行時[[SpringSoles]]能為跳躍蓄力，並讓彈跳更高。關閉時就只是普通跳躍。
- *slamming*：在空中按潛行時[[AnvilHeels]]會重砸下去。關閉時不會。
- *gusting*：按飾品鍵時[[GustBellows]]會吹出疾風。關閉時它們什麼也吹不出來。
- *dashing*：按飾品鍵時[[DashBracer]]會衝刺。關閉時不會。
- *jetpacking*：在重量輕的地方[[Jetpack]]會推進和剎車。關閉時它推不動任何東西。
- *magnetising*：[[MagneticBoots]]會把你吸在你飄過去碰到的東西上。關閉時它們什麼也吸不住，並會鬆開。
- *auto_stepping*：使用觸屏操作時，你不用跳就能走上一格。關閉時你需要跳。
- *finger_aiming*：使用觸屏操作時，可以用手指瞄準方塊。關閉時所有人都用準星瞄準。

## /difficulty

*/difficulty peaceful*、*easy*、*normal* 或 *hard* 設定世界的難度。和平難度會在下一刻移除所有敵對生物。難度如何改變敵對生物的傷害，見[[guide:combat|戰鬥頁面]]。

## /locate

*/locate* 尋找離你最近的某種地點，並回答它的座標和距離，比如“最近的村莊在 412 -880，距離 976 格”。搜尋可能需要一點時間；完成後才會回答。

| 命令 | 尋找 | 給出的座標 |
|---|---|---|
| */locate biome <biome>* | 4096 格內的生物群系 | 它的一列（X 和 Z） |
| */locate village* | 4096 格內的村莊 | 它的中心（X 和 Z） |
| */locate ruin* | 2048 格內的廢墟 | 它的門（X、Y 和 Z） |
| */locate crypt* | 2048 格內的墓穴 | 它的門（X、Y 和 Z） |
| */locate sanctuary* | 2048 格內的聖所 | 它的門（X、Y 和 Z） |
| */locate temple* | 4096 格內的埋藏神殿 | 它的入口（X、Y 和 Z） |
| */locate fortress* | 4096 格內的陷落要塞 | 它的入口（X、Y 和 Z） |
| */locate sunken_city* | 4096 格內的沉沒之城 | 它的入口（X、Y 和 Z） |
| */locate shipwreck* | 2048 格內的沉船 | 它的箱子（X、Y 和 Z） |
| */locate drowned_town* | 4096 格內的水下小鎮 | 它的位置（X、Y 和 Z） |
| */locate ship_graveyard* | 4096 格內的船隻墳場 | 它的位置（X、Y 和 Z） |
| */locate blue_hole* | 4096 格內的藍洞 | 它的位置（X、Y 和 Z） |
| */locate barrier_reef* | 4096 格內的堡礁 | 它的位置（X、Y 和 Z） |
| */locate sargasso_sea* | 4096 格內的馬尾藻海 | 它的位置（X、Y 和 Z） |
| */locate lush_caves* | 2048 格內的繁茂洞穴 | 其中的一個點（X、Y 和 Z） |
| */locate crystal_caves* | 2048 格內的水晶洞穴 | 其中的一個點（X、Y 和 Z） |
| */locate basalt_galleries* | 2048 格內的玄武岩長廊 | 其中的一個點（X、Y 和 Z） |
| */locate limestone_halls* | 2048 格內的石灰岩大廳 | 其中的一個點（X、Y 和 Z） |
| */locate glowworm_grottoes* | 2048 格內的發光蟲洞窟 | 其中的一個點（X、Y 和 Z） |

- 繁茂洞穴、水晶洞穴和玄武岩長廊只存在於深層世界。
- 建立時沒有村莊或地牢的世界會回答說它沒有。
- 海洋奇觀只存在於有新海洋的世界。見[[guide:seas|海洋與島嶼]]。
- 村莊和地牢裡有什麼，見[[guide:structures|建築]]。

### 生物群系鍵名

*/locate biome* 接受生物群系的鍵名，比如 */locate biome jungle*。模組新增的生物群系要帶上它的名稱空間，比如 *mymod:name*；基礎遊戲的也可以寫成 *rustcraft:jungle*。

{{table commands.biomes | 生物群系 | 鍵名}}

## /tp

*/tp 412 70 -880* 把你帶到那裡，你的腳在高度 70：整數的 X 或 Z 表示那一格的中間。寫成 *~* 的座標表示你所在的位置，*~10* 或 *~-10* 表示離它若干格：*/tp ~ ~50 ~* 把你抬高 50 格。選一個高於地面的高度，否則你會落在地裡面；*/locate* 回答的座標是個不錯的起點。

*/tp Alice* 把你帶到 Alice 所站的地方，如果她在牆上行走，也會把你帶到牆上；帶空格的名字要放在引號裡：*/tp "Bad Guy"*。

## 建造

這些命令像[[guide:architect|建築師模式]]一樣改變方塊，但不需要它的工具：每條命令都是一次編輯，*/undo* 可以撤回。座標可以像 */tp* 一樣寫成 *~*。

- */fill 0 64 0 10 70 10 stone hollow*：在方塊之後，按這個順序，每項都可選：填充的格子（*solid*、*hollow*、*walls*、*outline*）、形狀（*cuboid*、*cylinder*、*sphere*）和可以改變的格子（*all*，*empty* 表示空的格子，*blocks* 表示有東西的格子）。
- */setblock ~ ~ ~5 oak_door@south*：放置一個方塊；門或床會完整放下。
- */replace 0 64 0 10 70 10 stone glass*：把方框裡某種方塊全部換成另一種；兩邊都可以用 *air*。
- */copy 0 64 0 10 70 10*，然後 */paste 40 64 0 90 skip_air*：複製一個方框，然後把它的最低角放在那裡，旋轉 90、180 或 270 度，如果你寫了 *skip_air*，就跳過它的空格子。*/cut* 先複製，再清空。
- */stack 0 64 0 10 70 10 east 3*：把一個方框朝 *north*、*south*、*east*、*west*、*up* 或 *down* 重複三次。
- */blueprint save hut 0 64 0 10 70 10* 把一個方框儲存到你的遊戲資料夾裡，*/blueprint load hut* 複製它，準備在任何世界裡 */paste*，*/blueprint list* 列出它們的名字。

方塊的名字和 */give* 裡一樣，如果有朝向，就在 *@* 後面寫上：*oak_stairs@north*。用逗號分隔的幾個方塊會混合起來：*stone,stone,cobblestone* 表示三分之二是石頭。

## 生物

- */summon sheep*：在你瞄準的地方，或你正前方，召來一隻綿羊。*/summon wolf 3 ~ ~ ~10 tame*：在南邊十格處召來三隻馴服的狼。*baby* 讓它是幼年的，*still* 讓它待在原地不動。一次最多 64 個；首領有自己的出現方式，巨人則用 */giant*。
- */kill hostiles*：移除 64 格內或你給出的半徑內的敵對生物：*/kill sheep 20*。*items* 清除地上的東西。首領、有人騎著的坐騎和馴服的生物會留下，回答會告訴你有多少被放過以及原因。要連你自己馴服的生物一起移除，寫出它們的種類並加上 *tame*：*/kill wolf 8 tame*。其他玩家的馴服生物總會留下。寫出一個生物的 id（Claude 能讀到它），就只移除那一個。

## 玩家

- */effect swiftness 60 2*：效果、秒數、等級，如果不是給你自己，再加上一位玩家：*/effect swiftness 60 2 Alice*。*/effect clear* 結束所有效果。
- */heal*：恢復全部生命值和食物值。
- */clear dirt*：從你身上拿走一種物品，*/clear all* 拿走除了你穿戴的飾品以外的一切。
- */enchant sharpness 3*：給你手裡的物品附魔，如果不寫等級，就用它的最高等級。
- */spawnpoint*：你死後會回到這裡，直到你在床上睡覺為止；*/spawnpoint 0 64 0* 設在另一個地方。

## 用來表演

- */explode ~ ~ ~20 6*：在那裡引發一次這個威力的爆炸，4 相當於一個 TNT，最多 12。*/undo* 修復不了它。
- */lightning ~10 ~*：劈中一列中最高的方塊。
- */sound mob/sheep/cry1*：為你周圍的玩家播放一個聲音，如果你願意，可以加上 0 到 4 的音量。
- */title The gates open | at midnight*：在所有人的螢幕上顯示一個標題，*|* 之後是標題下方的一行字。

## 在官方伺服器上

這些命令對所有人開放，只在官方伺服器上有效。

- */party invite Alex*：邀請 Alex 加入你的隊伍；Alex 用 */party accept* 回應。發出邀請的人是隊長：隊長進入傳送門時，整個隊伍會去同一場遊戲。*/party list* 顯示隊伍，*/party leave* 離開隊伍，隊長可以用 */party kick* 踢出成員。
- */profile*：開啟你的資料：你的等級、你的碎晶和你的紀錄。
- */workshop*：開啟裝扮的工坊；*/workshop buy <cosmetic>*、*/workshop equip <cosmetic>* 和 */workshop unequip <kind>* 可以在聊天中做同樣的事。

## /list

*/list* 按字母順序回答線上的玩家：“2 名玩家線上：Alex, Steve”。任何人都可以執行它。

## /report

在官方伺服器上，*/report Alex insults in the chat* 會把一份關於 Alex 的舉報發給管理團隊，Alex 必須線上；理由是必填的，最多 200 個字元。任何人都可以執行它，每小時幾次。在其他地方，它會回答說只在官方伺服器上可用。在所有伺服器上，聊天欄每 10 秒最多接受一位玩家的 5 條訊息。

## 管理員命令

這些命令管理誰可以在專用伺服器上游戲。

- */op Alex*、*/deop Alex*：讓 Alex 成為管理員，或取消管理員身份。
- */kick Alex too loud*：斷開 Alex 的連線，Alex 會看到“你被踢出了伺服器：too loud”。
- */ban Alex griefing*：斷開 Alex 的連線，並從此拒絕其加入，附上理由。*/pardon Alex* 解除封禁。
- */whitelist on* 和 */whitelist off*：開啟時，只有白名單上的玩家和管理員可以加入。*/whitelist add Alex*、*/whitelist remove Alex* 和 */whitelist list* 用來管理它。

比較名字時不區分大小寫。除了 */kick* 之外，玩家不需要線上。帶空格的名字要放在引號裡：*/ban "Bad Guy"*。在領域中，成員改為在“領域”標籤頁中管理，只有 */kick* 有效。
