# コマンド

コマンドはチャットで打つ：**T**を押すか、**/** を押すとスラッシュを打った状態でチャットが開く。打っている間、チャットがコマンド名、引数、アイテム名を提案してくれる：**Tab**で候補を採用し、**上**と**下**で候補の間を移動する。すでに間違いとわかっている行には、サーバーが返すはずの答えが表示される。

## 誰が使えるか

- **シングルプレイ**では、すべてのコマンドを使える。
- **サーバー**では、*/list*、*/report*、*/orders* と公式サーバーのコマンド（*/party*、*/profile*、*/workshop*）は誰でも使える。ほかのコマンドはすべて、MODが加えたものも含めて**オペレーター**用だ。ほかの人には「/…を使うにはオペレーターである必要がある」と返ってくる。オペレーターになるには[[guide:multiplayer|マルチプレイ]]を見よう。
- コマンドの答えは、打った人にだけ届く。

## すべてのコマンド

- */time set <dawn|day|noon|dusk|night|midnight|hours>*：時計が次にその時刻を示す時まで進める。*/time add <hours>* で時間を経過させる。
- */give <item> <count> [player]*：自分か、名前を挙げたプレイヤーにアイテムを与える。
- */gamemode <survival|creative|adventure|spectator>*：自分のゲームモードを変える。
- */spectator*：スペクテイターに切り替えるか、前のモードに戻す。
- */gamerule <rule> [true|false]*：世界のルールをオンかオフにするか、今の値を教える。
- */weather <clear|rain|thunder> [seconds]*：天気を決める。
- */difficulty <peaceful|easy|normal|hard>*：世界の難易度を決める。
- */locate <place>*：一番近いバイオーム、村、ダンジョン、難破船、海の驚異、洞窟のバイオームを探す。
- */tp <x> <y> <z>*：その座標へ移動する。*/tp <player>* でプレイヤーの所へ移動する。
- */giant <titan|wyrm|behemoth> [size]*：目の前に巨人を連れてくる。*/giant kill* で一番近い巨人を倒す。[[guide:giants|巨人]]を見よう。
- */fill <x1> <y1> <z1> <x2> <y2> <z2> <block> [fill] [shape] [cells]*：2つの角の間の箱をブロックか *air* で埋める。*/undo* と */redo* で最後の編集を取り消し、やり直す。[[guide:architect|建築家モード]]を見よう。
- */setblock*、*/replace*、*/copy*、*/cut*、*/paste*、*/stack*、*/blueprint*：手を使わずにブロックを変える（下の「建築」を見よう）。
- */summon <mob> [count] [x] [y] [z] [baby|tame|still]*：生き物を連れてくる。*/kill <all|hostiles|animals|items|mob|id> [radius] [tame]* で取り除く（下の「生き物」を見よう）。
- */effect*、*/heal*、*/clear*、*/enchant*、*/spawnpoint*：自分か、プレイヤーに作用する（下の「プレイヤー」を見よう）。
- */explode*、*/lightning*、*/sound*、*/title*：演出用（下を見よう）。
- */find <block> [radius]*：ある種類の一番近いブロックを、128ブロック先まで教える。*/seed* で世界のシードを教える。
- */agent <on|off>*：シングルプレイで、あなたのコンピューターのプログラム、Claude CodeのようなAIエージェントが、あなたが遊んでいる間にあなたとしてあなたの世界で行動できるようにする：あなたの居場所を見て、ブロックを読み、建て、コマンドを実行し、チャットに書く。その建築はどれも */undo* で取り消せる編集だ。オンにするまでオフ。*/agent off* か、世界を出るとオフになる。
- */claude <message>*：自分の世界で、Claudeと話す。Claudeは一緒に建て、隣で遊び、頼めばあなたのキャラクターを代わりに操作する。*/claude* だけを打つとスレッドが開く。あなたのコンピューターにClaude Codeが必要。[[guide:claude|Claude]]を見よう。
- */list*：オンラインのプレイヤーの名前を挙げる。誰でも使える。
- */report <player> <reason>*：公式サーバーのモデレーターにプレイヤーを通報する。誰でも使える。
- */bug [何が起きたか]*：今見たバグについてコンピューターが知っていることを、あとで調べる人のために残す：最後の1分間の映像と、サーバー側（シングルプレイではあなた自身のもの）では開いてからのゲーム全体。これは一歩ずつ再現できる。ゲームフォルダーの *bug-reports/* に入り、どこにも送られない。誰でも使える。
- */op <player>*、*/deop <player>*：プレイヤーをオペレーターにするか、外す。
- */kick <player> [reason]*：プレイヤーを切断する。
- */ban <player> [reason]*、*/pardon <player>*：プレイヤーをBANするか、BANを解く。
- */track lay <layout>*、*/track lift [all]*、*/track list*：線路を敷く、撤去する、一覧を出す。*/train spawn <car>*、*/train remove*、*/train list*：一番近い線路に車両を置く、取り除く、列車の一覧を出す。[[guide:trains|列車]]を見よう。
- */whitelist <on|off|list>*、*/whitelist <add|remove> <player>*：ホワイトリストを管理する。
- */transfer <player> <host:port>*：プレイヤーを別のサーバーへ送る。
- */vehicle <spawn|save|anchor|remove|list> [name]*：設計図から目の前に乗り物を出す、一番近い乗り物を設計図として保存する、錨を下ろすか外す、取り除く、一覧を出す。[[guide:vehicles|乗り物]]を見よう。
- */station list*、*/station tp <station>*、*/station found <name> <low|polar|fixed>*、*/station unlink <station>*：軌道ステーションの一覧を出す、その1つへ移動する、設立する、天糸を外す。[[guide:orbital-stations|軌道ステーション]]を見よう。
- */disaster <tornado|eruption|tsunami> [power] [distance] [seconds]*、*/disaster stop*、*/disaster list*：災害を呼ぶ、止める、荒れ狂っているものを教える。[[guide:disasters|災害]]を見よう。
- */orders*、*/orders take <number>*、*/orders drop <number>*：一番近い村の掲示板の依頼。誰でも使える。[[guide:trading|取引]]を見よう。
- */reload*：コンテンツのファイルを読み直す：ブロック、アイテム、レシピ、生き物。
- */packs*：ゲームのパック、世界でオンになっているもの、そのバージョン、MODの状態。*/modules*：世界でオンとオフになっている公式モジュールと、その体験。
- */savemap <name> <x1> <y1> <z1> <x2> <y2> <z2>*：2つの角の間の箱を、パックが同梱できる保存マップとして、ゲームフォルダの *saved_maps/* に書き出す。
- */party*、*/profile*、*/workshop*：公式サーバーで（下を見よう）。

*<山かっこ>* の言葉は必須、*[reason]* は省略できる。*a|b* はどちらか一方の言葉という意味。

## /give

- */give oak_log 64*
- */give iron_ingot 10*
- */give diamond_sword 1*

個数は必須で、0より大きい整数でなければならない。アイテムはコマンドを打った自分か、そのあとに名前を挙げたプレイヤーに渡る：*/give oak_log 64 Alice*。インベントリに入りきらない分は足元に落ちる。さらに36スタックまでで、それを超える分は失われ、答えにその数が出る。

### アイテム名

アイテム名は、英語名を小文字にしてスペースをアンダースコアにしたものだ：[[OakLog]]は *oak_log*、[[IronIngot]]は *iron_ingot*。大文字小文字は問わず、*OakLog* でも使える。打っている間にチャットが名前を提案してくれる。

いくつかのアイテムは、見えている名前とコマンド名が違う：

{{table commands.renamed | アイテム | コマンド名}}

すべてのアイテムは[[page:items|アイテムのページ]]にある。

## /time

*/time set day*（または *noon*）は次の正午へ、*/time set night*（または *midnight*）は次の真夜中へ、*dawn* と *dusk* は6時と18時へ進める。数字なら1日の時刻：*/time set 7.5*。*/time add 3* で3時間経過させる。時刻は自分が立っている場所のもの：丸い世界では場所ごとに時刻が違う（[[guide:weather|昼、夜、天気]]を見よう）。時計は決して戻らず、サーバーでは時刻がみんなにとって変わる。

## /weather

*/weather clear*、*/weather rain*、*/weather thunder* で、その天気が自然に続く長さだけ、または指定した秒数だけ（*/weather rain 600*）その天気を始め、そのあとはいつもどおりのサイクルが続く。世界全体にかかる。

## /gamemode

*/gamemode creative*、*/gamemode survival*、*/gamemode adventure* は自分のゲームモードだけを変える。大文字小文字は問わない。飛んでいる間にクリエイティブを抜けると着地する。*/spectator* でスペクテイターに切り替わり、誰にも見えずにブロックをすり抜けて飛び、何にも触れない。もう一度打つと前のモードに戻る。[[guide:game-modes|ゲームモード]]を見よう。

## /gamerule

*/gamerule hunger false* で世界のルールをオフに、*true* でまたオンにする。*/gamerule hunger* で今の値を教える。新しい世界では、ルールのパネルで別に決めない限り、*keep_inventory* 以外のすべてのルールがオンで、世界は保存するときにそれを保つ。

- *hunger*：食料が減る。オフなら満タンのまま。
- *natural_regen*：体力がひとりでに戻る。オフならポーションだけが回復する。
- *fall_damage*：落下で傷つく。
- *mob_spawning*：生き物がひとりでにやってくる。オフならスポーンエッグでしか来ない。
- *item_drops*：壊したもの、倒したものがアイテムを落とし、死んだ人も持ち物を落とす。オフなら何も落ちず、死んだ人はインベントリを保つ。
- *keep_inventory*：デフォルトでオフ。オンなら死んだ人はインベントリと経験値を保つ。壊したもの、倒したものは相変わらず落とす：*/gamerule keep_inventory true*。
- *daylight_cycle*：1日が進む。オフなら時刻が止まる。
- *weather*：天気がひとりでに変わる。オフならそのまま。
- *pvp*：プレイヤー同士が傷つけ合える。
- *combat*：プレイヤーの武器での戦い方、*crossed*（交差する刃、デフォルト）か *classic*：*/gamerule combat classic*。クラシックは古いルールを保つ：急いだ攻撃、ジャンプのクリティカル、攻撃ごとの攻撃を受けない時間、盾を下ろさせる斧。
- *derailing*：カーブを速すぎる速度で走った列車は[[guide:trains|レール]]を外れ、ぶつかったものを壊す。オフならレールを外れない。

動きの種類ごとに1つのルールがあり、公式ネットワークのゲームがそれぞれ設定している（パルクールのコースではよじ登りなし、アリーナから落とされたプレイヤーを救うものはなし）：

- *sliding*：スライディング、そこからの幅跳び、受け身。オフならスライディング / 回転は何もせず、強い着地はそのまま痛い。
- *mantling*：高さ1〜2ブロックの段差をよじ登る。オフなら止められる。
- *wall_kicking*：空中で壁に向かってジャンプすると壁を蹴る。
- *gliding*：翼が開く。オフなら開かず、滑空中なら翼がたたまれる。
- *flapping*：翼の力：羽ばたき、[[StormWings]]のダッシュ、[[VeilWings]]のホバリング、乗っているワイバーンの羽ばたき。オフなら翼は滑空するだけで、ワイバーンは滑空しながら降りる。
- *grappling*：チェーングラップルや光の命綱のフックが引っかかる。オフなら投げられず、出ているチェーンは離される。
- *ziplining*：プレイヤーがジップラインにぶら下がる。オフならケーブルをつかめず、乗っている人は手を離す。
- *bouncing*：跳ねキノコがあなたを跳ね返す。オフなら傘は落下を受け止めるだけ。
- *blinking*：エーテルのルーン（エーテルステップ、昇る柱、エーテルの橋）。オフならどのルーンも唱えられない。すでに唱えた柱や橋は最後まで続く。
- *climbing*：[[IceAxe|ピッケル]]が壁に食い込む。オフなら食い込まず、登っている人は手を離す。
- *air_jumping*：[[GustAnklet|突風のアンクレット]]で空中でもう1回跳ぶ。オフなら空中でジャンプを押しても跳ばない。
- *rocketing*：空中でジャンプを押し続けている間、[[RocketBoots|ロケットブーツ]]が推進する。オフなら何も押さない。
- *slow_falling*：ジャンプを押し続けている間、[[DownCape|羽毛のマント]]が落下を支える。オフなら何も支えない。
- *charged_jumping*：地上でスニークを押し続けている間、[[SpringSoles|バネの靴底]]がジャンプをチャージし、跳ね返りを高くする。オフなら普通のジャンプ。
- *slamming*：空中でスニークを押すと、[[AnvilHeels|金床のかかと]]で叩きつける。オフなら叩きつけない。
- *gusting*：アクセサリーキーを押すと[[GustBellows|突風のふいご]]が吹く。オフなら何も吹かない。
- *dashing*：アクセサリーキーを押すと[[DashBracer|ダッシュの腕当て]]で突進する。オフなら突進しない。
- *jetpacking*：重さが小さい場所で[[Jetpack|ジェットパック]]が推進しブレーキをかける。オフなら何も押さない。
- *magnetising*：漂ってぶつかったものに[[MagneticBoots|磁気ブーツ]]が張りつく。オフなら何もつかまず、離れる。
- *auto_stepping*：タッチ操作で、ジャンプせずにブロックを1つ上がる。オフならジャンプする。
- *finger_aiming*：タッチ操作で、指でブロックを狙える。オフならみんな照準で狙う。

## /difficulty

*/difficulty peaceful*、*easy*、*normal*、*hard* で世界の難易度を決める。ピースフルにすると、次のティックですべての敵対モブがいなくなる。難易度で敵対モブのダメージがどう変わるかは[[guide:combat|戦闘のページ]]にある。

## /locate

*/locate* は、ある種類の一番近い場所を探し、座標と距離で答える。たとえば「一番近い村は412 -880、976ブロック先」。探すのに少し時間がかかることがあり、終わると答えが来る。

| コマンド | 探すもの | 座標の場所 |
|---|---|---|
| */locate biome <biome>* | 4096ブロック以内のバイオーム | その中の1列（XとZ） |
| */locate village* | 4096ブロック以内の村 | その中心（XとZ） |
| */locate ruin* | 2048ブロック以内の遺跡 | その入口（X、Y、Z） |
| */locate crypt* | 2048ブロック以内の地下墓所 | その入口（X、Y、Z） |
| */locate sanctuary* | 2048ブロック以内の聖域 | その入口（X、Y、Z） |
| */locate temple* | 4096ブロック以内の埋もれた神殿 | その入口（X、Y、Z） |
| */locate fortress* | 4096ブロック以内の崩れた要塞 | その入口（X、Y、Z） |
| */locate sunken_city* | 4096ブロック以内の沈んだ都市 | その入口（X、Y、Z） |
| */locate shipwreck* | 2048ブロック以内の難破船 | そのチェスト（X、Y、Z） |
| */locate drowned_town* | 4096ブロック以内の水没した町 | その場所（X、Y、Z） |
| */locate ship_graveyard* | 4096ブロック以内の船の墓場 | その場所（X、Y、Z） |
| */locate blue_hole* | 4096ブロック以内のブルーホール | その場所（X、Y、Z） |
| */locate barrier_reef* | 4096ブロック以内のバリアリーフ | その場所（X、Y、Z） |
| */locate sargasso_sea* | 4096ブロック以内のサルガッソーの海 | その場所（X、Y、Z） |
| */locate lush_caves* | 2048ブロック以内の緑の洞窟 | その中の1地点（X、Y、Z） |
| */locate crystal_caves* | 2048ブロック以内の水晶の洞窟 | その中の1地点（X、Y、Z） |
| */locate basalt_galleries* | 2048ブロック以内の玄武岩の回廊 | その中の1地点（X、Y、Z） |
| */locate limestone_halls* | 2048ブロック以内の石灰岩の広間 | その中の1地点（X、Y、Z） |
| */locate glowworm_grottoes* | 2048ブロック以内のツチボタルの洞穴 | その中の1地点（X、Y、Z） |

- 緑の洞窟、水晶の洞窟、玄武岩の回廊は、深い世界にしかない。
- 村やダンジョンなしで作られた世界では、ないと答える。
- 海の驚異は、新しい海のある世界にしかない。[[guide:seas|海と島]]を見よう。
- 村やダンジョンの中身については[[guide:structures|構造物]]を見よう。

### バイオームのキー

*/locate biome* はバイオームのキーをとる。たとえば */locate biome jungle*。MODが加えたバイオームは *mymod:name* のように名前空間つきで書く。基本のゲームのものは *rustcraft:jungle* とも書ける。

{{table commands.biomes | バイオーム | キー}}

## /tp

*/tp 412 70 -880* でそこへ移動し、足は高さ70になる：XやZの整数はそのブロックの真ん中だ。*~* と書いた座標は今いる所、*~10* や *~-10* はそこからのブロック数：*/tp ~ ~50 ~* で50ブロック持ち上がる。地面より上の高さを選ばないと、地面の中に着いてしまう。*/locate* が答える座標が手がかりになる。

*/tp Alice* でAliceが立っている所へ移動する。Aliceが壁の上を歩いていれば壁の上へ。スペースを含む名前は引用符で囲む：*/tp "Bad Guy"*。

## 建築

これらのコマンドは、[[guide:architect|建築家モード]]と同じくブロックを変えるが、その道具は使わない：どれも */undo* で取り消せる1回の編集だ。座標は */tp* と同じく *~* で書ける。

- */fill 0 64 0 10 70 10 stone hollow*：ブロックのあとに、この順で、それぞれ必要なら、埋め方（*solid*、*hollow*、*walls*、*outline*）、形（*cuboid*、*cylinder*、*sphere*）、変えてよいマス（*all*、何もないマスなら *empty*、何かあるマスなら *blocks*）。
- */setblock ~ ~ ~5 oak_door@south*：ブロックを1つ置く。ドアやベッドはまるごと置かれる。
- */replace 0 64 0 10 70 10 stone glass*：箱の中のある種類のブロックをすべて別のものに変える。*air* はどちら側にも使える。
- */copy 0 64 0 10 70 10*、次に */paste 40 64 0 90 skip_air*：箱をコピーし、その一番低い角をそこにして、90、180、270度回して置く。*skip_air* と言えば空のマスは除く。*/cut* はコピーしてから空にする。
- */stack 0 64 0 10 70 10 east 3*：箱を *north*、*south*、*east*、*west*、*up*、*down* の方向へ3回繰り返す。
- */blueprint save hut 0 64 0 10 70 10* で箱をゲームフォルダに保存し、*/blueprint load hut* でコピーしてどの世界でも */paste* できるようにし、*/blueprint list* で名前を挙げる。

ブロックは */give* と同じように名前で指定し、向きがあれば *@* のあとに書く：*oak_stairs@north*。コンマで区切って複数書くと混ぜられる：*stone,stone,cobblestone* なら3分の2が石。

## 生き物

- */summon sheep*：狙った所か、すぐ前にヒツジを出す。*/summon wolf 3 ~ ~ ~10 tame*：10ブロック南に手なずけたオオカミを3匹。*baby* で子どもに、*still* でその場から動かないようにする。一度に64まで。ボスは独自の方法で、巨人は */giant* で来る。
- */kill hostiles*：64ブロック以内、または指定した半径以内の敵対モブを取り除く：*/kill sheep 20*。*items* で地面に落ちているものを片づける。ボス、人が乗っている乗用の動物、手なずけた生き物は残り、答えにいくつ残ったかとその理由が出る。自分の手なずけた生き物も取り除くには、種類を挙げて *tame* を足す：*/kill wolf 8 tame*。ほかのプレイヤーのものは常に残る。Claudeが読める生き物のidを指定すると、その1体だけを取り除く。

## プレイヤー

- */effect swiftness 60 2*：効果、その秒数、そのレベル、自分用でなければプレイヤー：*/effect swiftness 60 2 Alice*。*/effect clear* ですべて終わらせる。
- */heal*：体力と食料をすべて戻す。
- */clear dirt*：自分からアイテムを取り除く。*/clear all* で着けているアクセサリー以外すべて。
- */enchant sharpness 3*：手に持ったアイテムにエンチャントする。レベルを言わなければ最大レベル。
- */spawnpoint*：ベッドで眠るまで、死んだらここに戻る。*/spawnpoint 0 64 0* で別の場所。

## 演出用

- */explode ~ ~ ~20 6*：そこでこの強さの爆発。TNTは4、最大12。*/undo* では直らない。
- */lightning ~10 ~*：ある列の一番高いブロックに雷を落とす。
- */sound mob/sheep/cry1*：周りのプレイヤーに音を鳴らす。必要なら音量を0〜4で。
- */title 門が開く | 真夜中に*：すべての画面にタイトルを出し、*|* のあとはその下の行になる。

## 公式サーバーで

これらは誰でも使え、公式サーバーでだけ働く。

- */party invite Alex*：Alexをグループに招待する。Alexは */party accept* と答える。招待した人がリーダーになる：リーダーがポータルに入ると、グループ全員が同じゲームに行く。*/party list* でグループを表示し、*/party leave* で抜け、リーダーは */party kick* でメンバーを外せる。
- */profile*：プロフィールを開く：レベル、シャード、記録。
- */workshop*：コスメの工房を開く。*/workshop buy <cosmetic>*、*/workshop equip <cosmetic>*、*/workshop unequip <kind>* でチャットから同じことができる。

## /list

*/list* はオンラインのプレイヤーをアルファベット順に答える：「オンラインのプレイヤー2人：Alex、Steve」。誰でも使える。

## /report

公式サーバーで */report Alex チャットで暴言* と打つと、オンラインのAlexについての通報をモデレーターに送る。理由は必須で、200文字まで。誰でも使え、1時間に数回まで。ほかの場所では、公式サーバーでしか使えないと答える。どのサーバーでも、チャットが受け付けるのは1人のプレイヤーから10秒に5件まで。

## オペレーターのコマンド

専用サーバーで、誰が遊べるかを管理する。

- */op Alex*、*/deop Alex*：Alexをオペレーターにするか、外す。
- */kick Alex うるさすぎ*：Alexを切断し、Alexには「サーバーからキックされた：うるさすぎ」と表示される。
- */ban Alex 荒らし*：Alexを切断し、以後は理由つきで拒否する。*/pardon Alex* でBANを解く。
- */whitelist on* と */whitelist off*：オンのときは、ホワイトリストに載っているプレイヤーとオペレーターだけが参加できる。*/whitelist add Alex*、*/whitelist remove Alex*、*/whitelist list* で管理する。

名前は大文字と小文字を区別せずに比べる。*/kick* 以外は、プレイヤーがオンラインでなくてもいい。スペースを含む名前は引用符で囲む：*/ban "Bad Guy"*。レルムでは、メンバーは代わりにレルムタブから管理し、使えるのは */kick* だけ。
