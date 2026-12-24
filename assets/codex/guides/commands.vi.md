# Lệnh

Lệnh được gõ trong trò chuyện: nhấn **T**, hoặc **/** để mở trò chuyện với dấu gạch chéo đã gõ sẵn. Khi bạn gõ, trò chuyện gợi ý tên lệnh, đối số và tên vật phẩm: nhận gợi ý bằng **Tab**, đi qua lại bằng **Lên** và **Xuống**. Một dòng mà nó đã biết là sai thì hiện luôn câu máy chủ sẽ trả lời.

## Ai dùng được

- **Trong chơi đơn**, bạn chạy được mọi lệnh.
- **Trên máy chủ**, */list*, */report*, */orders* và các lệnh của máy chủ chính thức (*/party*, */profile*, */workshop*) dành cho mọi người. Mọi lệnh khác, kể cả lệnh do mod thêm vào, là của **người điều hành**; những người còn lại nhận được “Bạn phải là người điều hành để dùng /…”. Xem [[guide:multiplayer|nhiều người]] để biết cách trở thành người điều hành.
- Câu trả lời của một lệnh chỉ gửi cho người đã gõ nó.

## Tất cả lệnh

- */time set <dawn|day|noon|dusk|night|midnight|hours>*: nhảy tới lần kế tiếp đồng hồ chỉ giờ đó; */time add <hours>* cho trôi qua một số giờ.
- */give <item> <count> [player]*: đưa vật phẩm cho bạn, hoặc cho người chơi được nêu tên.
- */gamemode <survival|creative|adventure|spectator>*: đổi chế độ chơi của riêng bạn.
- */spectator*: chuyển bạn sang khán giả, hoặc về chế độ trước đó.
- */gamerule <rule> [true|false]*: bật hoặc tắt một luật của thế giới, hoặc cho biết luật đó.
- */weather <clear|rain|thunder> [seconds]*: đặt thời tiết.
- */difficulty <peaceful|easy|normal|hard>*: đặt độ khó của thế giới.
- */locate <place>*: tìm quần xã, làng, hầm ngục, xác tàu, kỳ quan của biển hoặc quần xã hang gần nhất.
- */tp <x> <y> <z>*: đưa bạn tới tọa độ đó; */tp <player>* đưa bạn tới chỗ một người chơi.
- */giant <titan|wyrm|behemoth> [size]*: gọi một người khổng lồ tới trước mặt bạn; */giant kill* đánh gục con gần nhất. Xem [[guide:giants|những người khổng lồ]].
- */fill <x1> <y1> <z1> <x2> <y2> <z2> <block> [fill] [shape] [cells]*: lấp đầy hộp giữa hai góc bằng một khối, hoặc *air*; */undo* và */redo* hoàn tác lần sửa cuối của bạn và làm lại nó. Xem [[guide:architect|chế độ Kiến trúc sư]].
- */setblock*, */replace*, */copy*, */cut*, */paste*, */stack*, */blueprint*: thay đổi các khối mà không cần động tay (xem Xây dựng, bên dưới).
- */summon <mob> [count] [x] [y] [z] [baby|tame|still]*: gọi sinh vật tới; */kill <all|hostiles|animals|items|mob|id> [radius] [tame]* đưa chúng đi (xem Sinh vật, bên dưới).
- */effect*, */heal*, */clear*, */enchant*, */spawnpoint*: tác động lên bạn, hoặc lên một người chơi (xem Người chơi, bên dưới).
- */explode*, */lightning*, */sound*, */title*: để làm màn trình diễn (xem bên dưới).
- */find <block> [radius]*: cho biết khối gần nhất của một loại, cách tới 128 khối; */seed* cho biết seed của thế giới.
- */agent <on|off>*: trong chơi đơn, cho phép một chương trình trên máy tính của bạn, một tác tử AI như Claude Code, hành động trong thế giới thay bạn trong lúc bạn chơi: biết bạn ở đâu, đọc các khối, xây, chạy lệnh, viết vào trò chuyện. Mỗi công trình của nó là một lần sửa mà */undo* hoàn tác được. Tắt cho tới khi bạn bật; */agent off*, hoặc rời thế giới, sẽ tắt nó.
- */claude <message>*: trong thế giới của riêng bạn, nói chuyện với Claude, kẻ xây cùng bạn, chơi bên cạnh bạn hoặc cầm quyền điều khiển của bạn khi được nhờ; gõ riêng */claude* thì mở các luồng của nó. Cần có Claude Code trên máy tính của bạn. Xem [[guide:claude|Claude]].
- */list*: nêu tên những người chơi trực tuyến. Dành cho mọi người.
- */report <player> <reason>*: báo cáo một người chơi với người kiểm duyệt của máy chủ chính thức. Dành cho mọi người.
- */bug [chuyện gì đã xảy ra]*: giữ lại những gì máy tính biết về lỗi bạn vừa thấy, cho người sẽ đi tìm nó: đoạn phim của phút vừa qua, và ở phía máy chủ (của chính bạn, khi chơi đơn) toàn bộ ván chơi từ lúc mở, có thể chạy lại từng bước. Nó nằm trong *bug-reports/* của thư mục trò chơi và không được gửi đi đâu. Dành cho mọi người.
- */op <player>*, */deop <player>*: cho một người chơi làm người điều hành, hoặc thôi làm.
- */kick <player> [reason]*: ngắt kết nối một người chơi.
- */ban <player> [reason]*, */pardon <player>*: cấm một người chơi, hoặc bỏ lệnh cấm.
- */track lay <layout>*, */track lift [all]*, */track list*: đặt một tuyến đường ray, gỡ nó lên hoặc liệt kê các tuyến; */train spawn <car>*, */train remove*, */train list*: đặt một toa lên tuyến gần nhất, đưa nó đi hoặc liệt kê các đoàn tàu. Xem [[guide:trains|tàu hỏa]].
- */whitelist <on|off|list>*, */whitelist <add|remove> <player>*: quản lý danh sách cho phép.
- */transfer <player> <host:port>*: gửi một người chơi sang máy chủ khác.
- */vehicle <spawn|save|anchor|remove|list> [name]*: hạ một phương tiện từ bản thiết kế xuống trước mặt bạn, lưu phương tiện gần nhất thành bản thiết kế, neo hoặc thả nó, gỡ nó đi, hoặc liệt kê chúng. Xem [[guide:vehicles|phương tiện]].
- */station list*, */station tp <station>*, */station found <name> <low|polar|fixed>*, */station unlink <station>*: liệt kê các trạm quỹ đạo, đưa bạn tới một trạm, lập một trạm, hoặc thả Sợi Chỉ của nó. Xem [[guide:orbital-stations|trạm quỹ đạo]].
- */disaster <tornado|eruption|tsunami> [power] [distance] [seconds]*, */disaster stop*, */disaster list*: gọi một thiên tai, dừng nó, hoặc cho biết những gì đang hoành hành. Xem [[guide:disasters|thiên tai]].
- */orders*, */orders take <number>*, */orders drop <number>*: các đơn hàng của bảng đơn hàng làng gần bạn nhất. Dành cho mọi người. Xem [[guide:trading|trao đổi]].
- */reload*: đọc lại các tệp nội dung: khối, vật phẩm, công thức, sinh vật.
- */packs*: các gói của trò chơi, gói nào đang bật trong thế giới, phiên bản của chúng và trạng thái các mod; */modules*: các mô-đun chính thức mà thế giới bật và tắt, cùng trải nghiệm của nó.
- */savemap <name> <x1> <y1> <z1> <x2> <y2> <z2>*: ghi hộp giữa hai góc thành một bản đồ đã lưu, trong *saved_maps/* của thư mục trò chơi, để một gói mang theo.
- */party*, */profile*, */workshop*: trên máy chủ chính thức (xem bên dưới).

Các từ trong *<angle brackets>* là bắt buộc; *[reason]* thì có thể bỏ. *a|b* nghĩa là một trong các từ đó.

## /give

- */give oak_log 64*
- */give iron_ingot 10*
- */give diamond_sword 1*

Số lượng là bắt buộc, và phải là số nguyên lớn hơn 0. Vật phẩm vào túi của bạn, người gõ lệnh, hoặc của người chơi bạn nêu tên phía sau: */give oak_log 64 Alice*. Những gì không vừa túi đồ thì rơi xuống chân bạn, tới 36 chồng nữa; quá mức đó là mất, và câu trả lời cho biết bao nhiêu.

### Tên vật phẩm

Tên của một vật phẩm trong lệnh là tên tiếng Anh viết thường, dùng dấu gạch dưới thay cho khoảng trắng: [[OakLog|khúc gỗ sồi]] là *oak_log*, [[IronIngot|thỏi sắt]] là *iron_ingot*. Chữ hoa chữ thường không quan trọng, và *OakLog* cũng dùng được. Trò chuyện gợi ý tên trong lúc bạn gõ.

Vài vật phẩm có tên trong lệnh khác với tên tiếng Anh của chúng:

{{table commands.renamed | Vật phẩm | Tên trong lệnh}}

Mọi vật phẩm đều có ở [[page:items|trang vật phẩm]].

## /time

*/time set day* (hoặc *noon*) nhảy tới buổi trưa kế tiếp, */time set night* (hoặc *midnight*) tới nửa đêm kế tiếp, *dawn* và *dusk* tới 6 giờ và 18 giờ; một con số là một giờ trong ngày: */time set 7.5*. */time add 3* cho ba giờ trôi qua. Giờ được tính là giờ ở nơi bạn đứng: trên một thế giới tròn, mỗi nơi có giờ riêng (xem [[guide:weather|ngày, đêm và thời tiết]]). Đồng hồ không bao giờ lùi, và trên máy chủ thì thời gian đổi cho tất cả mọi người.

## /weather

*/weather clear*, */weather rain* hoặc */weather thunder* bắt đầu kiểu thời tiết đó trong khoảng thời gian nó tự kéo dài, hoặc trong số giây bạn nêu (*/weather rain 600*), rồi chu kỳ tiếp tục như thường. Nó áp dụng cho cả thế giới.

## /gamemode

*/gamemode creative*, */gamemode survival* hoặc */gamemode adventure* chỉ đổi chế độ chơi của riêng bạn. Chữ hoa chữ thường không quan trọng. Rời chế độ sáng tạo khi đang bay thì bạn được hạ xuống đất. */spectator* chuyển bạn sang khán giả, nơi bạn bay xuyên qua các khối mà không ai thấy và không chạm vào gì; gõ lần nữa thì trả lại chế độ trước đó. Xem [[guide:game-modes|chế độ chơi]].

## /gamerule

*/gamerule hunger false* tắt một luật của thế giới, *true* bật lại; */gamerule hunger* cho biết nó đang thế nào. Trong thế giới mới, mọi luật trừ *keep_inventory* đều bật, trừ khi bảng Luật của nó đặt khác đi, và thế giới giữ chúng khi được lưu.

- *hunger*: thức ăn giảm dần. Khi tắt, nó luôn đầy.
- *natural_regen*: máu tự hồi. Khi tắt, chỉ thuốc mới hồi máu.
- *fall_damage*: cú rơi gây đau.
- *mob_spawning*: sinh vật tự xuất hiện. Khi tắt, chỉ trứng triệu hồi mới đưa chúng tới.
- *item_drops*: những gì bị phá hoặc bị giết rơi ra vật phẩm, và người chết rơi đồ của mình. Khi tắt, không gì rơi ra, và người chết giữ túi đồ.
- *keep_inventory*: mặc định tắt. Khi bật, người chết giữ túi đồ và kinh nghiệm; những gì bị phá hoặc bị giết vẫn rơi đồ: */gamerule keep_inventory true*.
- *daylight_cycle*: ngày trôi qua. Khi tắt, giờ trong ngày đứng yên.
- *weather*: thời tiết tự thay đổi. Khi tắt, nó giữ nguyên.
- *pvp*: người chơi có thể làm nhau bị thương.
- *combat*: cách người chơi đánh bằng vũ khí, *crossed* (kiếm giao nhau, mặc định) hoặc *classic* (cổ điển): */gamerule combat classic*. Cổ điển giữ các luật cũ: đòn vội, đòn chí mạng khi nhảy, một khoảnh khắc miễn nhiễm sau mỗi cú trúng, và rìu đánh rơi khiên.
- *derailing*: tàu chạy quá nhanh ở khúc cua sẽ rời khỏi [[guide:trains|đường ray]], và phá những gì nó gặp. Khi tắt, đường ray giữ được tàu.

Mỗi họ động tác có một luật, mà các trò chơi của mạng chính thức đặt theo ý mình (không trèo gờ trên đường parkour, không gì cứu người chơi bị đánh văng khỏi đấu trường):

- *sliding*: cú trượt, cú nhảy xa từ đó và cú lăn. Khi tắt, Trượt / lăn không làm gì, và cú tiếp đất mạnh gây đau ngay.
- *mantling*: trèo lên gờ cao một hoặc hai khối. Khi tắt, gờ chặn bạn lại.
- *wall_kicking*: nhấn Nhảy trên không áp vào tường thì đạp bật ra.
- *gliding*: cánh mở ra. Khi tắt thì không, và đang lượn thì cánh gập lại.
- *flapping*: sức mạnh của cánh: vỗ cánh, cú lao vút của [[StormWings|Cánh Bão Tố]], lơ lửng của [[VeilWings|Cánh Màn Che]], và nhịp vỗ của rồng hai chân đang cưỡi. Khi tắt, cánh chỉ lượn, và rồng hai chân lượn xuống.
- *grappling*: cái móc của móc xích hoặc dây sáng bám được. Khi tắt, nó không được ném, và dây đang căng thì buông ra.
- *ziplining*: người chơi đu được dây trượt. Khi tắt, không bám được cáp, và người đang trượt thì rơi xuống.
- *bouncing*: nấm nảy hất bạn bật lên. Khi tắt, mũ nấm chỉ đỡ cú rơi.
- *blinking*: các rune ê-te (bước ê-te, cột vươn và cầu ê-te). Khi tắt, không rune nào thi triển được; cột hoặc cầu đã dựng thì vẫn chạy hết thời gian.
- *climbing*: [[IceAxe|rìu băng]] cắm vào tường. Khi tắt thì không, và người đang leo thì rơi xuống.
- *air_jumping*: [[GustAnklet|Vòng chân gió]] cho nhảy thêm một lần trên không. Khi tắt, nhấn Nhảy trên không thì không có gì.
- *rocketing*: [[RocketBoots|Giày tên lửa]] đẩy khi giữ Nhảy trên không. Khi tắt, chúng không đẩy gì.
- *slow_falling*: [[DownCape|Áo choàng lông tơ]] hãm cú rơi khi giữ Nhảy. Khi tắt, nó không hãm gì.
- *charged_jumping*: [[SpringSoles|Đế lò xo]] nạp cú nhảy khi giữ Lén trên mặt đất, và làm cú nảy cao hơn. Khi tắt, cú nhảy là cú nhảy thường.
- *slamming*: [[AnvilHeels|Gót đe]] giáng xuống khi nhấn Lén trên không. Khi tắt thì không.
- *gusting*: [[GustBellows|Ống bễ gió]] thổi khi nhấn phím phụ kiện. Khi tắt, chúng không thổi gì.
- *dashing*: [[DashBracer|Vòng tay lướt]] lướt đi khi nhấn phím phụ kiện. Khi tắt thì không.
- *jetpacking*: [[Jetpack|jetpack]] đẩy và phanh ở nơi bạn nhẹ. Khi tắt, nó không đẩy gì.
- *magnetising*: [[MagneticBoots|giày từ tính]] giữ bạn vào thứ bạn trôi tới. Khi tắt, chúng không bám gì và buông ra.
- *auto_stepping*: với các nút cảm ứng, bạn bước lên một khối mà không cần nhảy. Khi tắt thì phải nhảy.
- *finger_aiming*: với các nút cảm ứng, có thể ngắm khối bằng ngón tay. Khi tắt, mọi người ngắm bằng tâm ngắm.

## /difficulty

*/difficulty peaceful*, *easy*, *normal* hoặc *hard* đặt độ khó của thế giới. Hòa bình xóa mọi sinh vật thù địch ở nhịp kế tiếp. Độ khó thay đổi sát thương của kẻ thù thế nào thì xem ở [[guide:combat|trang chiến đấu]].

## /locate

*/locate* tìm nơi gần bạn nhất thuộc một loại và trả lời bằng tọa độ cùng khoảng cách, ví dụ “Làng gần nhất ở 412 -880, cách 976 khối”. Việc tìm có thể mất một lát; câu trả lời đến khi xong.

| Lệnh | Tìm | Tọa độ của |
|---|---|---|
| */locate biome <biome>* | Một quần xã, trong vòng 4096 khối | Một cột của nó (X và Z) |
| */locate village* | Một ngôi làng, trong vòng 4096 khối | Trung tâm của nó (X và Z) |
| */locate ruin* | Một tàn tích, trong vòng 2048 khối | Cửa của nó (X, Y và Z) |
| */locate crypt* | Một hầm mộ, trong vòng 2048 khối | Cửa của nó (X, Y và Z) |
| */locate sanctuary* | Một thánh địa, trong vòng 2048 khối | Cửa của nó (X, Y và Z) |
| */locate temple* | Một đền bị chôn vùi, trong vòng 4096 khối | Lối vào của nó (X, Y và Z) |
| */locate fortress* | Một pháo đài đổ nát, trong vòng 4096 khối | Lối vào của nó (X, Y và Z) |
| */locate sunken_city* | Một thành phố chìm, trong vòng 4096 khối | Lối vào của nó (X, Y và Z) |
| */locate shipwreck* | Một xác tàu, trong vòng 2048 khối | Rương của nó (X, Y và Z) |
| */locate drowned_town* | Một thị trấn chìm, trong vòng 4096 khối | Vị trí của nó (X, Y và Z) |
| */locate ship_graveyard* | Một nghĩa địa tàu, trong vòng 4096 khối | Vị trí của nó (X, Y và Z) |
| */locate blue_hole* | Một hố xanh, trong vòng 4096 khối | Vị trí của nó (X, Y và Z) |
| */locate barrier_reef* | Một rạn san hô chắn bờ, trong vòng 4096 khối | Vị trí của nó (X, Y và Z) |
| */locate sargasso_sea* | Một biển rong mơ, trong vòng 4096 khối | Vị trí của nó (X, Y và Z) |
| */locate lush_caves* | Hang tươi tốt, trong vòng 2048 khối | Một điểm bên trong (X, Y và Z) |
| */locate crystal_caves* | Hang pha lê, trong vòng 2048 khối | Một điểm bên trong (X, Y và Z) |
| */locate basalt_galleries* | Đường hầm bazan, trong vòng 2048 khối | Một điểm bên trong (X, Y và Z) |
| */locate limestone_halls* | Sảnh đá vôi, trong vòng 2048 khối | Một điểm bên trong (X, Y và Z) |
| */locate glowworm_grottoes* | Động đom đóm, trong vòng 2048 khối | Một điểm bên trong (X, Y và Z) |

- Hang tươi tốt, hang pha lê và đường hầm bazan chỉ có trong các thế giới sâu.
- Thế giới được tạo mà không có làng hay hầm ngục thì trả lời là không có.
- Các kỳ quan của biển chỉ có trong những thế giới có biển mới. Xem [[guide:seas|biển và đảo]].
- Xem [[guide:structures|công trình]] để biết làng và hầm ngục có gì.

### Khóa của các quần xã

*/locate biome* nhận khóa của một quần xã, như */locate biome jungle*. Quần xã do mod thêm vào được viết kèm không gian tên của nó, như *mymod:name*; quần xã của trò chơi gốc cũng viết được là *rustcraft:jungle*.

{{table commands.biomes | Quần xã | Khóa}}

## /tp

*/tp 412 70 -880* đưa bạn tới đó, chân ở độ cao 70: X hoặc Z là số nguyên thì tính ở giữa khối. Tọa độ viết *~* là chỗ bạn đang đứng, còn *~10* hoặc *~-10* là cách đó bấy nhiêu khối: */tp ~ ~50 ~* nâng bạn lên 50 khối. Hãy chọn độ cao trên mặt đất, nếu không bạn sẽ nằm trong đất; tọa độ mà */locate* trả lời là điểm khởi đầu tốt.

*/tp Alice* đưa bạn tới chỗ Alice đứng, kể cả trên tường nếu Alice đang đi trên đó; tên có khoảng trắng thì đặt trong dấu ngoặc kép: */tp "Bad Guy"*.

## Xây dựng

Các lệnh này thay đổi các khối như [[guide:architect|chế độ Kiến trúc sư]], mà không cần công cụ của nó: mỗi lệnh là một lần sửa, */undo* hoàn tác được. Tọa độ có thể viết *~*, như với */tp*.

- */fill 0 64 0 10 70 10 stone hollow*: sau tên khối, theo thứ tự này và mỗi thứ đều tùy ý, là các ô được lấp (*solid*, *hollow*, *walls*, *outline*), hình dạng (*cuboid*, *cylinder*, *sphere*) và những ô được phép đổi (*all*, *empty* cho các ô trống, *blocks* cho các ô đang có khối).
- */setblock ~ ~ ~5 oak_door@south*: đặt một khối; cửa hoặc giường thì đặt nguyên cả cái.
- */replace 0 64 0 10 70 10 stone glass*: đổi mọi khối của một loại thành loại khác trong một hộp; *air* dùng được ở cả hai bên.
- */copy 0 64 0 10 70 10*, rồi */paste 40 64 0 90 skip_air*: sao chép một hộp, rồi đặt nó với góc thấp nhất ở đó, xoay 90, 180 hoặc 270 độ, bỏ qua các ô trống nếu bạn ghi *skip_air*. */cut* sao chép rồi dọn trống.
- */stack 0 64 0 10 70 10 east 3*: lặp lại một hộp ba lần về phía *north*, *south*, *east*, *west*, *up* hoặc *down*.
- */blueprint save hut 0 64 0 10 70 10* giữ một hộp trong thư mục trò chơi, */blueprint load hut* sao chép nó, sẵn sàng để */paste* trong bất kỳ thế giới nào, và */blueprint list* liệt kê tên chúng.

Khối được gọi tên như trong */give*, kèm hướng sau dấu *@* nếu nó có hướng: *oak_stairs@north*. Vài khối cách nhau bằng dấu phẩy tạo thành hỗn hợp: *stone,stone,cobblestone* là hai phần ba đá.

## Sinh vật

- */summon sheep*: một con cừu ở nơi bạn nhắm, hoặc ngay phía trước. */summon wolf 3 ~ ~ ~10 tame*: ba con sói đã thuần, cách mười khối về phía nam. *baby* cho ra con non, và *still* giữ nó đứng yên tại chỗ. Tối đa 64 con cùng lúc; các con trùm đến theo cách riêng, còn người khổng lồ thì bằng */giant*.
- */kill hostiles*: đưa đi các sinh vật thù địch trong vòng 64 khối, hoặc trong bán kính bạn nêu: */kill sheep 20*. *items* dọn những gì nằm trên mặt đất. Trùm, con vật đang có người cưỡi và sinh vật đã thuần thì ở lại, và câu trả lời cho biết bao nhiêu con được chừa lại và vì sao. Để đưa đi cả sinh vật đã thuần của bạn, hãy nêu loài của chúng và thêm *tame*: */kill wolf 8 tame*. Những con của người chơi khác thì luôn ở lại. Id của một sinh vật, thứ mà Claude đọc được, chỉ đưa đi đúng con đó.

## Người chơi

- */effect swiftness 60 2*: hiệu ứng, số giây, cấp, và một người chơi nếu không phải cho bạn: */effect swiftness 60 2 Alice*. */effect clear* kết thúc tất cả.
- */heal*: hồi đầy máu và thức ăn.
- */clear dirt*: lấy một loại vật phẩm khỏi bạn, */clear all* lấy hết trừ các phụ kiện bạn đang đeo.
- */enchant sharpness 3*: phù phép món đồ trên tay bạn, ở cấp cao nhất nếu bạn không nêu cấp.
- */spawnpoint*: khi chết bạn trở lại ở đây, cho tới khi bạn ngủ trên một chiếc giường; */spawnpoint 0 64 0* cho một nơi khác.

## Làm màn trình diễn

- */explode ~ ~ ~20 6*: một vụ nổ có sức mạnh này ở đó, 4 bằng một khối TNT, tối đa 12. */undo* không sửa lại được.
- */lightning ~10 ~*: đánh sét vào khối cao nhất của một cột.
- */sound mob/sheep/cry1*: phát một âm thanh cho người chơi quanh bạn, kèm âm lượng từ 0 đến 4 nếu muốn.
- */title Cổng đã mở | lúc nửa đêm*: hiện một tiêu đề trên mọi màn hình, và sau dấu *|* là một dòng bên dưới.

## Trên máy chủ chính thức

Các lệnh này dành cho mọi người, và chỉ dùng được trên máy chủ chính thức.

- */party invite Alex*: mời Alex vào nhóm của bạn; Alex trả lời */party accept*. Người mời là trưởng nhóm: khi trưởng nhóm đi qua một cổng, cả nhóm vào cùng một ván. */party list* cho xem nhóm, */party leave* rời nhóm, và trưởng nhóm có thể */party kick* một thành viên.
- */profile*: mở hồ sơ của bạn: cấp, mảnh và kỷ lục.
- */workshop*: mở Xưởng đồ trang trí; */workshop buy <cosmetic>*, */workshop equip <cosmetic>* và */workshop unequip <kind>* làm điều tương tự từ trò chuyện.

## /list

*/list* trả lời bằng những người chơi trực tuyến, theo thứ tự bảng chữ cái: “2 người chơi trực tuyến: Alex, Steve”. Ai cũng chạy được.

## /report

Trên máy chủ chính thức, */report Alex chửi bới trong trò chuyện* gửi một báo cáo về Alex, người phải đang trực tuyến, tới người kiểm duyệt; lý do là bắt buộc, dài tối đa 200 ký tự. Ai cũng chạy được, vài lần mỗi giờ. Ở nơi khác, nó trả lời rằng lệnh chỉ dùng được trên máy chủ chính thức. Trên mọi máy chủ, trò chuyện nhận tối đa 5 tin nhắn trong 10 giây từ mỗi người chơi.

## Lệnh của người điều hành

Các lệnh này quản lý ai được chơi trên một máy chủ riêng.

- */op Alex*, */deop Alex*: cho Alex làm người điều hành, hoặc thôi làm.
- */kick Alex quá ồn*: ngắt kết nối Alex, người này thấy “Bạn đã bị đuổi khỏi máy chủ: quá ồn”.
- */ban Alex phá hoại*: ngắt kết nối Alex và từ chối Alex từ đó về sau, kèm lý do. */pardon Alex* bỏ lệnh cấm.
- */whitelist on* và */whitelist off*: khi bật, chỉ người chơi trong danh sách cho phép và người điều hành mới vào được. */whitelist add Alex*, */whitelist remove Alex* và */whitelist list* quản lý danh sách đó.

Tên được so sánh không phân biệt chữ hoa chữ thường. Trừ với */kick*, người chơi không cần đang trực tuyến. Tên có khoảng trắng thì đặt trong dấu ngoặc kép: */ban "Bad Guy"*. Trên một realm, thành viên được quản lý từ thẻ Realms, và chỉ */kick* có tác dụng.
