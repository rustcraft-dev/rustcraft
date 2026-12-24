# 명령어

명령어는 채팅에 입력해요. **T**를 누르거나, **/**를 누르면 슬래시가 이미 입력된 채로 채팅이 열려요. 입력하는 동안 채팅이 명령어 이름, 인수, 아이템 이름을 제안해요. **Tab**으로 고르고, **위**와 **아래** 화살표로 옮겨 다녀요. 이미 틀린 줄 아는 명령어에는 서버가 할 대답을 미리 보여 줘요.

## 누가 쓸 수 있나요

- **싱글플레이**에서는 모든 명령어를 쓸 수 있어요.
- **서버**에서는 */list*, */report*, */orders*, 그리고 공식 서버의 명령어(*/party*, */profile*, */workshop*)를 누구나 쓸 수 있어요. 모드가 더한 것을 포함해 다른 명령어는 모두 **관리자**용이고, 다른 사람에게는 "/…을(를) 쓰려면 관리자여야 해요"라고 나와요. 관리자가 되려면 [[guide:multiplayer|멀티플레이]]를 보세요.
- 명령어의 답은 입력한 사람에게만 가요.

## 모든 명령어

- */time set <dawn|day|noon|dusk|night|midnight|시각>*: 시계가 다음에 그 시각이 되는 때로 건너뛰어요. */time add <시간>*은 그만큼 시간을 보내요.
- */give <아이템> <개수> [플레이어]*: 너에게, 또는 이름을 적은 플레이어에게 아이템을 줘요.
- */gamemode <survival|creative|adventure|spectator>*: 네 게임 모드를 바꿔요.
- */spectator*: 관전으로 바꾸거나 전에 쓰던 모드로 돌아가요.
- */gamerule <규칙> [true|false]*: 월드의 규칙을 켜거나 끄고, 또는 지금 값을 알려 줘요.
- */weather <clear|rain|thunder> [초]*: 날씨를 정해요.
- */difficulty <peaceful|easy|normal|hard>*: 월드의 난이도를 정해요.
- */locate <장소>*: 가장 가까운 생물 군계, 마을, 던전, 난파선, 바다의 불가사의, 동굴 생물 군계를 찾아요.
- */tp <x> <y> <z>*: 이 좌표로 데려가요. */tp <플레이어>*는 그 플레이어에게 데려가요.
- */giant <titan|wyrm|behemoth> [크기]*: 네 앞에 거인을 불러요. */giant kill*은 가장 가까운 거인을 쓰러뜨려요. [[guide:giants|거인]]을 보세요.
- */fill <x1> <y1> <z1> <x2> <y2> <z2> <블록> [채우기] [모양] [칸]*: 두 모서리 사이의 상자를 블록이나 *air*로 채워요. */undo*와 */redo*는 마지막 편집을 되돌리고 다시 해요. [[guide:architect|건축가 모드]]를 보세요.
- */setblock*, */replace*, */copy*, */cut*, */paste*, */stack*, */blueprint*: 손을 쓰지 않고 블록을 바꿔요(아래의 건축을 보세요).
- */summon <몹> [개수] [x] [y] [z] [baby|tame|still]*: 생물을 불러요. */kill <all|hostiles|animals|items|몹|id> [반지름] [tame]*은 없애요(아래의 생물을 보세요).
- */effect*, */heal*, */clear*, */enchant*, */spawnpoint*: 너나 다른 플레이어에게 작용해요(아래의 플레이어를 보세요).
- */explode*, */lightning*, */sound*, */title*: 볼거리를 위한 거예요(아래를 보세요).
- */find <블록> [반지름]*: 그 종류 중 가장 가까운 블록을 128블록까지 찾아 알려 줘요. */seed*는 월드의 시드를 알려 줘요.
- */agent <on|off>*: 싱글플레이에서, 네 컴퓨터의 프로그램(Claude Code 같은 AI 에이전트)이 플레이하는 동안 네 월드에서 너로서 움직이게 해요. 네가 있는 곳을 보고, 블록을 읽고, 짓고, 명령어를 실행하고, 채팅에 써요. 지은 것마다 */undo*로 되돌릴 수 있는 편집이에요. 네가 켜기 전에는 꺼져 있고, */agent off*를 쓰거나 월드를 나가면 꺼져요.
- */claude <메시지>*: 네 월드에서 Claude에게 말을 걸어요. 함께 짓고, 곁에서 놀고, 부탁하면 네 조작을 맡아요. */claude*만 쓰면 스레드가 열려요. 네 컴퓨터에 Claude Code가 필요해요. [[guide:claude|Claude]]를 보세요.
- */list*: 접속 중인 플레이어의 이름을 알려 줘요. 누구나 쓸 수 있어요.
- */report <플레이어> <이유>*: 공식 서버의 운영진에게 플레이어를 신고해요. 누구나 쓸 수 있어요.
- */bug [무엇이 잘못됐는지]*: 방금 본 버그에 대해 컴퓨터가 아는 것을 나중에 찾아볼 사람을 위해 남겨요: 마지막 1분의 영상, 그리고 서버 쪽(싱글플레이에서는 당신의 서버)에서는 연 뒤의 게임 전체로, 한 단계씩 다시 실행할 수 있어요. 게임 폴더의 *bug-reports/* 에 저장되며 어디에도 보내지 않아요. 누구나 쓸 수 있어요.
- */op <플레이어>*, */deop <플레이어>*: 플레이어를 관리자로 만들거나 관리자에서 빼요.
- */kick <플레이어> [이유]*: 플레이어를 내보내요.
- */ban <플레이어> [이유]*, */pardon <플레이어>*: 플레이어를 차단하거나 차단을 풀어요.
- */track lay <배치>*, */track lift [all]*, */track list*: 철길을 깔거나, 걷어 내거나, 목록을 보여 줘요. */train spawn <차량>*, */train remove*, */train list*: 가장 가까운 철길에 차량을 놓거나, 없애거나, 기차 목록을 보여 줘요. [[guide:trains|기차]]를 보세요.
- */whitelist <on|off|list>*, */whitelist <add|remove> <플레이어>*: 허용 목록을 관리해요.
- */transfer <플레이어> <호스트:포트>*: 플레이어를 다른 서버로 보내요.
- */vehicle <spawn|save|anchor|remove|list> [이름]*: 네 앞에 설계도의 탈것을 띄우거나, 가장 가까운 탈것을 설계도로 저장하거나, 닻을 내리거나 올리거나, 없애거나, 목록을 보여 줘요. [[guide:vehicles|탈것]]을 보세요.
- */station list*, */station tp <정거장>*, */station found <이름> <low|polar|fixed>*, */station unlink <정거장>*: 궤도 정거장 목록을 보여 주거나, 데려가거나, 세우거나, 실을 놓아줘요. [[guide:orbital-stations|궤도 정거장]]을 보세요.
- */disaster <tornado|eruption|tsunami> [위력] [거리] [초]*, */disaster stop*, */disaster list*: 재해를 부르거나, 멈추거나, 무엇이 진행 중인지 알려 줘요. [[guide:disasters|자연재해]]를 보세요.
- */orders*, */orders take <번호>*, */orders drop <번호>*: 가장 가까운 마을 게시판의 주문이에요. 누구나 쓸 수 있어요. [[guide:trading|거래]]를 보세요.
- */reload*: 콘텐츠 파일을 다시 읽어요. 블록, 아이템, 제작법, 생물이에요.
- */packs*: 게임의 팩, 월드에서 켜진 팩, 버전과 모드 상태를 알려 줘요. */modules*: 월드에서 켜지고 꺼진 공식 모듈과 월드의 플레이 방식이에요.
- */savemap <이름> <x1> <y1> <z1> <x2> <y2> <z2>*: 두 모서리 사이의 상자를 게임 폴더의 *saved_maps/*에 저장된 맵으로 써요. 팩에 넣을 수 있어요.
- */party*, */profile*, */workshop*: 공식 서버에서 써요(아래를 보세요).

*<꺾쇠괄호>* 안의 말은 꼭 필요하고, *[이유]*는 빼도 돼요. *a|b*는 둘 중 하나라는 뜻이에요.

## /give

- */give oak_log 64*
- */give iron_ingot 10*
- */give diamond_sword 1*

개수는 꼭 필요하고, 0보다 큰 정수여야 해요. 아이템은 명령어를 입력한 너에게, 또는 뒤에 이름을 적은 플레이어에게 가요: */give oak_log 64 Alice*. 인벤토리에 다 들어가지 않으면 발밑에 36묶음까지 더 떨어져요. 그보다 많은 것은 사라지고, 몇 개인지 답에 나와요.

### 아이템 이름

아이템의 이름은 영어 이름을 소문자로 쓰고 띄어쓰기를 밑줄로 바꾼 거예요. [[OakLog]]은 *oak_log*, [[IronIngot]]는 *iron_ingot*이에요. 대소문자는 상관없고 *OakLog*도 돼요. 입력하는 동안 채팅이 이름을 제안해요.

몇몇 아이템은 명령어 이름이 화면에 보이는 이름과 달라요.

{{table commands.renamed | 아이템 | 명령어 이름}}

모든 아이템은 [[page:items|아이템 페이지]]에 있어요.

## /time

*/time set day*(또는 *noon*)는 다음 정오로, */time set night*(또는 *midnight*)는 다음 자정으로, *dawn*과 *dusk*는 6시와 18시로 건너뛰어요. 숫자는 하루 중의 시각이에요: */time set 7.5*. */time add 3*은 세 시간을 보내요. 시각은 네가 선 곳의 것이에요. 둥근 월드에서는 곳마다 달라요([[guide:weather|낮과 밤, 날씨]]를 보세요). 시계는 절대 뒤로 가지 않고, 서버에서는 모두의 시간이 바뀌어요.

## /weather

*/weather clear*, */weather rain*, */weather thunder*는 그 날씨를 시작해요. 저절로 왔을 때만큼 이어지거나, 적은 초만큼 이어져요(*/weather rain 600*). 그 뒤에는 평소처럼 바뀌어요. 월드 전체에 적용돼요.

## /gamemode

*/gamemode creative*, */gamemode survival*, */gamemode adventure*는 네 게임 모드만 바꿔요. 대소문자는 상관없어요. 날고 있을 때 크리에이티브에서 나가면 땅에 내려앉아요. */spectator*는 관전으로 바꿔요. 보이지 않게 블록을 뚫고 날고 아무것도 건드리지 않아요. 다시 입력하면 전에 쓰던 모드로 돌아가요. [[guide:game-modes|게임 모드]]를 보세요.

## /gamerule

*/gamerule hunger false*는 월드의 규칙을 끄고, *true*는 다시 켜요. */gamerule hunger*는 지금 값을 알려 줘요. 새 월드에서는 규칙 패널에서 달리 정하지 않았다면 *keep_inventory* 말고 모든 규칙이 켜져 있고, 월드를 저장할 때 함께 저장돼요.

- *hunger*: 음식이 줄어요. 끄면 가득 찬 채로 있어요.
- *natural_regen*: 체력이 저절로 돌아와요. 끄면 물약으로만 회복해요.
- *fall_damage*: 떨어지면 다쳐요.
- *mob_spawning*: 생물이 저절로 나와요. 끄면 생성 알로만 나와요.
- *item_drops*: 부서지거나 죽은 것이 아이템을 떨어뜨리고, 죽은 플레이어도 떨어뜨려요. 끄면 아무것도 떨어지지 않고, 죽어도 인벤토리를 지켜요.
- *keep_inventory*: 기본은 꺼짐이에요. 켜면 죽어도 인벤토리와 경험치를 지키고, 부서지거나 죽은 것은 그대로 떨어뜨려요: */gamerule keep_inventory true*.
- *daylight_cycle*: 하루가 흘러가요. 끄면 시각이 멈춰요.
- *weather*: 날씨가 저절로 바뀌어요. 끄면 그대로 있어요.
- *pvp*: 플레이어끼리 서로 다치게 할 수 있어요.
- *combat*: 플레이어가 무기로 싸우는 방식이에요. *crossed*(엇갈리는 칼날, 기본값) 또는 *classic*(클래식)이에요: */gamerule combat classic*. 클래식은 옛 규칙이에요. 서두른 공격, 점프 치명타, 맞을 때마다 생기는 무적 시간, 방패를 내려뜨리는 도끼가 있어요.
- *derailing*: 굽은 길을 너무 빨리 달린 기차가 [[guide:trains|선로]]를 벗어나고, 부딪힌 것을 부숴요. 끄면 선로를 지켜요.

동작마다 규칙이 하나씩 있어요. 공식 네트워크의 게임은 저마다 알맞게 정해요(파쿠르 코스에서는 턱 오르기 금지, 투기장에서는 밀려난 플레이어를 살려 줄 것 없음).

- *sliding*: 슬라이딩, 거기서 이어지는 멀리뛰기, 구르기. 끄면 슬라이딩 / 구르기가 아무것도 하지 않고, 세게 착지하면 바로 다쳐요.
- *mantling*: 한두 블록 높이의 턱을 올라가요. 끄면 턱에 막혀요.
- *wall_kicking*: 공중에서 벽을 향해 점프하면 벽을 차요.
- *gliding*: 날개가 펼쳐져요. 끄면 펼쳐지지 않고, 활공 중이면 접혀요.
- *flapping*: 날개의 능력이에요. 날갯짓, [[StormWings]]의 돌진, [[VeilWings]]의 제자리 날기, 타고 있는 와이번의 날갯짓이에요. 끄면 날개는 활공만 하고, 와이번은 활공해 내려가요.
- *grappling*: 사슬 갈고리나 빛의 끈의 갈고리가 걸려요. 끄면 던져지지 않고, 이미 나간 사슬은 풀려요.
- *ziplining*: 플레이어가 짚라인에 매달려요. 끄면 케이블이 잡히지 않고, 타고 있던 사람은 놓아요.
- *bouncing*: 튕김 버섯이 너를 도로 튕겨 올려요. 끄면 갓이 낙하만 받아 줘요.
- *blinking*: 에테르 룬(에테르 걸음, 솟는 기둥, 에테르 다리)이에요. 끄면 룬을 시전할 수 없고, 이미 시전한 기둥이나 다리는 끝까지 이어져요.
- *climbing*: [[IceAxe|얼음 도끼]]가 벽에 박혀요. 끄면 박히지 않고, 오르던 사람은 놓아요.
- *air_jumping*: [[GustAnklet|돌풍 발찌]]로 공중에서 한 번 더 점프해요. 끄면 공중에서 점프를 눌러도 뛰지 않아요.
- *rocketing*: 공중에서 점프를 누르고 있으면 [[RocketBoots|로켓 부츠]]가 밀어 올려요. 끄면 아무것도 밀지 않아요.
- *slow_falling*: 점프를 누르고 있으면 [[DownCape|깃털 망토]]가 낙하를 붙잡아 줘요. 끄면 붙잡지 않아요.
- *charged_jumping*: 땅에서 웅크리기를 누르고 있으면 [[SpringSoles|용수철 밑창]]이 점프를 모으고, 튕길 때 더 높이 올려요. 끄면 보통 점프예요.
- *slamming*: 공중에서 웅크리기를 누르면 [[AnvilHeels|모루 굽]]이 내려찍어요. 끄면 하지 않아요.
- *gusting*: 장신구 키를 누르면 [[GustBellows|돌풍 풀무]]가 바람을 뿜어요. 끄면 뿜지 않아요.
- *dashing*: 장신구 키를 누르면 [[DashBracer|돌진 팔찌]]로 돌진해요. 끄면 하지 않아요.
- *jetpacking*: 무게가 거의 없는 곳에서 [[Jetpack|제트팩]]이 밀고 멈춰요. 끄면 아무것도 밀지 않아요.
- *magnetising*: 떠다니다 닿은 것에 [[MagneticBoots|자석 부츠]]가 너를 붙여요. 끄면 아무것도 붙잡지 않고 놓아요.
- *auto_stepping*: 터치 조작에서 점프하지 않고 블록을 걸어 올라가요. 끄면 점프해야 해요.
- *finger_aiming*: 터치 조작에서 손가락으로 블록을 조준할 수 있어요. 끄면 모두 조준점으로 조준해요.

## /difficulty

*/difficulty peaceful*, *easy*, *normal*, *hard*는 월드의 난이도를 정해요. 평화로움은 다음 틱에 모든 적대적인 생물을 없애요. 난이도가 적대적인 생물의 피해를 어떻게 바꾸는지는 [[guide:combat|전투 페이지]]에 있어요.

## /locate

*/locate*는 네게 가장 가까운 장소를 종류별로 찾아 좌표와 거리를 알려 줘요. 예를 들면 "가장 가까운 마을: 412 -880, 976블록 거리"예요. 찾는 데 시간이 조금 걸릴 수 있고, 끝나면 답이 와요.

| 명령어 | 찾는 것 | 어디의 좌표 |
|---|---|---|
| */locate biome <생물 군계>* | 생물 군계, 4096블록 안 | 그 안의 한 기둥 (X와 Z) |
| */locate village* | 마을, 4096블록 안 | 중심 (X와 Z) |
| */locate ruin* | 유적, 2048블록 안 | 문 (X, Y, Z) |
| */locate crypt* | 지하 묘지, 2048블록 안 | 문 (X, Y, Z) |
| */locate sanctuary* | 성소, 2048블록 안 | 문 (X, Y, Z) |
| */locate temple* | 묻힌 신전, 4096블록 안 | 입구 (X, Y, Z) |
| */locate fortress* | 무너진 요새, 4096블록 안 | 입구 (X, Y, Z) |
| */locate sunken_city* | 가라앉은 도시, 4096블록 안 | 입구 (X, Y, Z) |
| */locate shipwreck* | 난파선, 2048블록 안 | 상자 (X, Y, Z) |
| */locate drowned_town* | 물에 잠긴 마을, 4096블록 안 | 그 자리 (X, Y, Z) |
| */locate ship_graveyard* | 배들의 무덤, 4096블록 안 | 그 자리 (X, Y, Z) |
| */locate blue_hole* | 블루홀, 4096블록 안 | 그 자리 (X, Y, Z) |
| */locate barrier_reef* | 보초, 4096블록 안 | 그 자리 (X, Y, Z) |
| */locate sargasso_sea* | 사르가소해, 4096블록 안 | 그 자리 (X, Y, Z) |
| */locate lush_caves* | 무성한 동굴, 2048블록 안 | 그 안의 한 지점 (X, Y, Z) |
| */locate crystal_caves* | 수정 동굴, 2048블록 안 | 그 안의 한 지점 (X, Y, Z) |
| */locate basalt_galleries* | 현무암 회랑, 2048블록 안 | 그 안의 한 지점 (X, Y, Z) |
| */locate limestone_halls* | 석회암 전당, 2048블록 안 | 그 안의 한 지점 (X, Y, Z) |
| */locate glowworm_grottoes* | 반딧불이 동굴, 2048블록 안 | 그 안의 한 지점 (X, Y, Z) |

- 무성한 동굴, 수정 동굴, 현무암 회랑은 깊은 월드에만 있어요.
- 마을이나 던전 없이 만든 월드는 없다고 답해요.
- 바다의 불가사의는 새 바다가 있는 월드에만 있어요. [[guide:seas|바다와 섬]]을 보세요.
- 마을과 던전에 무엇이 있는지는 [[guide:structures|구조물]]을 보세요.

### 생물 군계 키

*/locate biome*에는 생물 군계의 키를 써요. */locate biome jungle*처럼요. 모드가 더한 생물 군계는 *mymod:name*처럼 이름 공간을 붙이고, 기본 게임의 것도 *rustcraft:jungle*처럼 쓸 수 있어요.

{{table commands.biomes | 생물 군계 | 키}}

## /tp

*/tp 412 70 -880*은 발이 높이 70에 오도록 그곳으로 데려가요. X나 Z가 정수면 블록 한가운데예요. *~*라고 쓴 좌표는 네가 있는 곳이고, *~10*이나 *~-10*은 거기서 그만큼 떨어진 곳이에요: */tp ~ ~50 ~*은 너를 50블록 위로 올려요. 땅보다 높은 높이를 고르세요. 아니면 땅속에 들어가요. */locate*가 알려 준 좌표로 시작하면 좋아요.

*/tp Alice*는 Alice가 선 곳으로 데려가요. Alice가 벽을 걷고 있으면 벽 위로도 가요. 띄어쓰기가 있는 이름은 따옴표로 묶어요: */tp "Bad Guy"*.

## 건축

이 명령어는 도구 없이 [[guide:architect|건축가 모드]]처럼 블록을 바꿔요. 하나하나가 */undo*로 되돌릴 수 있는 편집이에요. 좌표는 */tp*처럼 *~*로 쓸 수 있어요.

- */fill 0 64 0 10 70 10 stone hollow*: 블록 뒤에 이 순서로, 원하는 것만 적어요. 채울 칸(*solid*, *hollow*, *walls*, *outline*), 모양(*cuboid*, *cylinder*, *sphere*), 바뀌어도 되는 칸(*all*, 비어 있는 칸만이면 *empty*, 무언가 있는 칸만이면 *blocks*)이에요.
- */setblock ~ ~ ~5 oak_door@south*: 블록 하나를 놓아요. 문이나 침대는 통째로 놓여요.
- */replace 0 64 0 10 70 10 stone glass*: 상자 안에서 한 종류의 블록을 모두 다른 것으로 바꿔요. 양쪽 다 *air*를 쓸 수 있어요.
- */copy 0 64 0 10 70 10*, 그다음 */paste 40 64 0 90 skip_air*: 상자를 복사한 뒤, 가장 낮은 모서리가 거기에 오도록 놓아요. 90, 180, 270도로 돌리고, *skip_air*라고 쓰면 빈칸은 빼요. */cut*은 복사한 뒤 비워요.
- */stack 0 64 0 10 70 10 east 3*: 상자를 *north*, *south*, *east*, *west*, *up*, *down* 쪽으로 세 번 되풀이해요.
- */blueprint save hut 0 64 0 10 70 10*은 상자를 게임 폴더에 간직하고, */blueprint load hut*은 어느 월드에서든 */paste*할 수 있게 복사하고, */blueprint list*는 이름을 알려 줘요.

블록 이름은 */give*에서와 같고, 방향이 있으면 *@* 뒤에 적어요: *oak_stairs@north*. 여러 개를 쉼표로 나누면 섞여요. *stone,stone,cobblestone*은 3분의 2가 돌이에요.

## 생물

- */summon sheep*: 조준한 곳이나 바로 앞에 양을 불러요. */summon wolf 3 ~ ~ ~10 tame*: 남쪽 열 블록에 길들인 늑대 세 마리예요. *baby*는 새끼로, *still*은 선 자리에 가만히 있게 해요. 한꺼번에 64마리까지예요. 보스는 저마다의 방법으로 오고, 거인은 */giant*로 불러요.
- */kill hostiles*: 64블록 안, 또는 네가 적은 반지름 안의 적대적인 생물을 없애요: */kill sheep 20*. *items*는 땅에 놓인 것을 치워요. 보스, 누가 타고 있는 탈 것 동물, 길들인 생물은 남고, 몇 마리가 왜 남았는지 답에 나와요. 네가 길들인 생물도 없애려면 종류를 적고 *tame*을 붙이세요: */kill wolf 8 tame*. 다른 플레이어의 것은 언제나 남아요. Claude가 읽을 수 있는 생물의 id를 쓰면 그 하나만 없애요.

## 플레이어

- */effect swiftness 60 2*: 효과, 초, 레벨, 그리고 네가 아니면 플레이어예요: */effect swiftness 60 2 Alice*. */effect clear*는 모든 효과를 끝내요.
- */heal*: 체력과 음식을 모두 돌려줘요.
- */clear dirt*: 네게서 아이템 하나를 없애고, */clear all*은 착용한 장신구만 빼고 전부 없애요.
- */enchant sharpness 3*: 손에 든 아이템에 마법을 부여해요. 레벨을 안 적으면 가장 높은 레벨이에요.
- */spawnpoint*: 침대에서 잘 때까지, 죽으면 여기로 돌아와요. 다른 곳이면 */spawnpoint 0 64 0*이에요.

## 볼거리

- */explode ~ ~ ~20 6*: 거기에 이 위력의 폭발을 일으켜요. TNT가 4이고 최대는 12예요. */undo*로 고칠 수 없어요.
- */lightning ~10 ~*: 한 기둥에서 가장 높은 블록에 번개를 쳐요.
- */sound mob/sheep/cry1*: 둘레의 플레이어에게 소리를 들려줘요. 원하면 0에서 4까지 음량을 붙여요.
- */title 문이 열린다 | 자정에*: 모든 화면에 제목을 띄우고, *|* 뒤에 적은 줄을 그 아래에 보여 줘요.

## 공식 서버에서

누구나 쓸 수 있고, 공식 서버에서만 돼요.

- */party invite Alex*: Alex를 네 그룹에 초대해요. Alex는 */party accept*로 답해요. 초대한 사람이 리더예요. 리더가 포털에 들어가면 그룹 모두가 같은 게임으로 가요. */party list*는 그룹을 보여 주고, */party leave*는 나가고, 리더는 */party kick*으로 멤버를 내보낼 수 있어요.
- */profile*: 네 프로필을 열어요. 레벨, 파편, 기록이에요.
- */workshop*: 꾸미기 공방을 열어요. */workshop buy <꾸미기>*, */workshop equip <꾸미기>*, */workshop unequip <종류>*는 채팅에서 같은 일을 해요.

## /list

*/list*는 접속 중인 플레이어를 알파벳순으로 알려 줘요: "접속 중 2명: Alex, Steve". 누구나 쓸 수 있어요.

## /report

공식 서버에서 */report Alex 채팅에서 욕설*은 접속 중인 Alex에 대한 신고를 운영진에게 보내요. 이유는 꼭 필요하고 200자까지예요. 누구나 1시간에 몇 번 쓸 수 있어요. 다른 곳에서는 공식 서버에서만 된다고 답해요. 모든 서버에서 채팅은 플레이어마다 10초에 메시지 5개까지예요.

## 관리자 명령어

전용 서버에서 누가 플레이할 수 있는지 관리해요.

- */op Alex*, */deop Alex*: Alex를 관리자로 만들거나 관리자에서 빼요.
- */kick Alex 너무 시끄러움*: Alex를 내보내고, Alex에게는 "서버에서 내보내졌어요: 너무 시끄러움"이라고 보여요.
- */ban Alex 테러*: Alex를 내보내고 그 뒤로 이유와 함께 접속을 거절해요. */pardon Alex*는 차단을 풀어요.
- */whitelist on*과 */whitelist off*: 켜면 허용 목록에 있는 플레이어와 관리자만 들어올 수 있어요. */whitelist add Alex*, */whitelist remove Alex*, */whitelist list*로 관리해요.

이름은 대소문자를 가리지 않아요. */kick* 말고는 플레이어가 접속 중이 아니어도 돼요. 띄어쓰기가 있는 이름은 따옴표로 묶어요: */ban "Bad Guy"*. 렐름에서는 멤버를 렐름(Realms) 탭에서 관리하고, */kick*만 돼요.
