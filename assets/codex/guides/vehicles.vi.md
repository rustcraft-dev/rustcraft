# Phương tiện

Thuyền, xe, máy bay và khí cầu lái được dựng từng khối một, rồi chuyển động theo vật lý: phương tiện nổi nhờ lượng nước mà thân nó đẩy ra, lăn trên bánh xe, bay bằng cánh. Khối nào cũng ghép vào được; chỉ vài bộ phận làm cho nó chạy.

## Dựng một chiếc

1. Đặt một [[VehicleCore|Lõi Phương Tiện]] ở nơi bạn muốn bắt đầu: nó rời khỏi lưới của thế giới và thành một phương tiện một khối, đã thả neo để không rơi trong lúc bạn dựng.
2. Đặt các khối áp vào nó, và áp vào những khối đã đặt trên nó: chúng thuộc về phương tiện, không thuộc về thế giới. Phá chúng như mọi khối.
3. Đặt tay lái ở chỗ người lái ngồi: nó quay về phía trước của phương tiện.
4. Dùng lõi (nút phải) bằng tay không, hoặc khi cầm dụng cụ, để kéo neo: phương tiện rơi, nổi hoặc lăn. Dùng lần nữa để thả neo ngay tại chỗ. Bạn nghe tiếng xích, và một dòng chữ phía trên thanh nhanh cho biết neo đang thế nào. Khi trên tay là một khối, nút phải đặt nó áp vào lõi, như với mọi khối.

Bộ phận nào cũng chế tạo được: trình duyệt vật phẩm cho biết cách làm. Ở chế độ Sáng tạo, */vehicle spawn* hạ một chiếc làm sẵn xuống trước mặt bạn: *raft*, *motorboat*, *trawler*, *schooner*, *coaster*, *buggy*, *biplane* hoặc *airship*. */vehicle save <name>* lưu phương tiện gần bạn nhất thành bản thiết kế, và */vehicle spawn <name>* hạ lại nó.

## Các bộ phận

| Bộ phận | Tác dụng |
|---|---|
| Tay lái | Ghế của người lái; phía trước của phương tiện là hướng nó quay về |
| Động cơ | Cấp sức cho chân vịt và bánh xe; càng nhiều động cơ càng khỏe. Đốt nhiên liệu |
| Chân vịt | Đẩy theo hướng của nó, trong không khí, và mạnh gấp bốn trong nước; cần một động cơ |
| Bánh xe | Lăn trên mặt đất, trục nằm theo hướng của nó; những bánh ở nửa trước thì bẻ lái. Đặt chúng ở các góc của lớp dưới cùng: chúng nâng thân xe lên khỏi mặt đất một chút |
| Cánh | Một tấm phẳng tạo lực nâng và giữ thăng bằng khi không khí hoặc nước chảy qua nó |
| Cánh tà | Một chiếc cánh mà người lái xoay được: cánh nâng, cánh liệng hoặc bánh lái tùy vị trí của nó |
| Khí cầu | Nâng lên trong không khí, và giữ độ cao của phương tiện |
| Động cơ đẩy | Đẩy mạnh theo hướng của nó mà không cần động cơ; đốt nhiên liệu nhanh gấp đôi |
| Con quay hồi chuyển | Giữ phương tiện thẳng đứng và xoay nó quanh trục đứng |

Khi bạn cầm một bộ phận, phương tiện gần bạn nhất cho thấy nó sẽ chuyển động thế nào: trọng tâm (vàng), phía trước (trắng), hướng đẩy của từng chân vịt (xanh lá) và động cơ đẩy (cam), lực nâng của từng cánh (xanh dương) và từng bánh xe.

## Nhiên liệu

Động cơ và động cơ đẩy đốt những gì lò nung đốt được: [[Coal|than đá]], [[Charcoal|than củi]], ván gỗ, que gỗ, một xô dung nham. Dùng nhiên liệu lên một động cơ hoặc động cơ đẩy (nút phải) để đổ một phần vào bình của phương tiện, bình này chứa được hai mươi cục than; lén nếu bạn muốn đặt một khối áp vào nó. Một động cơ chạy hết công suất đốt một cục than trong 80 giây, như lò nung; khi nghỉ hoặc đã thả neo, phương tiện không đốt gì. Hết nhiên liệu, động cơ và động cơ đẩy ngừng chạy; khí cầu, cánh và con quay hồi chuyển thì không cần. Phương tiện hạ xuống bằng */vehicle spawn* có sẵn bình đầy, và chiếc được lái ở chế độ Sáng tạo thì không đốt gì.

## Nổi

Khối nào nặng bằng vật liệu của khối đó: ván gỗ nổi, đá và sắt chìm. Không khí được thân tàu bao kín cũng tính: một khoang có tường ở mọi phía và chỉ hở phía trên làm nổi được cả thân tàu nặng, cho tới khi một lỗ ở sàn hay ở tường để nước tràn vào.

## Thuyền

Có thể dựng thuyền từ các mô-đun thân tàu, mỗi mô-đun là nguyên một khúc thân rộng 3, 5 hoặc 7 khối: một mũi tàu, bao nhiêu đoạn thân tùy ý, một đuôi tàu. Đặt mô-đun đầu tiên áp vào cạnh một [[AnchorWinch|tời neo]], lõi của con thuyền (dùng bằng tay không, nó thả hoặc kéo neo như Lõi Phương Tiện), và các mô-đun sau áp vào mô-đun trước. Trên boong là chỗ của [[HelmSeat|ghế lái]], [[ShipWheel|bánh lái tàu]] hoặc [[Wheelhouse|buồng lái]], tất cả đều là chỗ cầm lái quay về phía trước, rồi [[Cabin|nhà boong]] và [[Lifeboat|xuồng cứu sinh]].

- [[OutboardMotor|Động cơ gắn ngoài]], ở vách đuôi, là động cơ và chân vịt trong một: nó đốt nhiên liệu và xoay khi bạn bẻ lái.
- [[ShipScrew|Chân vịt và bánh lái]], dưới đuôi tàu, đẩy mạnh hơn chân vịt thường nhưng cần động cơ; bánh lái của nó chỉ xoay được thuyền khi thuyền đang đi. Một [[ShipFunnel|ống khói]] là một động cơ bằng ba cái.
- [[SailMast|Cột buồm và buồm chính]] không cần nhiên liệu: đẩy tới để giương buồm, và gió biển đưa thuyền đi, tốt nhất khi gió thổi ngang, kém một chút khi xuôi gió, và không đi được khi đâm thẳng vào gió. Gió xoay chậm một vòng trong vài ngày.
- [[Foresail|Rầm mũi và buồm mũi]] ở mũi thuyền, gồm hai cánh buồm tam giác, giúp mọi cánh buồm trên thuyền đi sát hướng gió hơn: thuyền có nó hướng vào gió được sâu hơn trước khi đứng gió, và đi ngược gió sát khỏe hơn.
- Gió mạnh lên khi mưa, và thổi dữ nhất khi giông bão. Khi gió mạnh lên, buồm được thu một nấc, rồi hai nấc: chúng hạ xuống một chút và đẩy ít đi, nên thuyền trong bão chạy khỏe ngang với khi gió đẹp, và vẫn đứng vững.
- Khi cầm lái một chiếc thuyền buồm, hoa gió ở góc màn hình cho biết gió tới từ đâu so với mũi thuyền, thổi mạnh thế nào, hướng buồm (xuôi gió, gió chếch sau, gió ngang, gió chếch trước, ngược gió sát, đứng gió), buồm ăn gió bao nhiêu ở hướng đó, và đã thu mấy nấc buồm. Lá cờ đuôi nheo trên đỉnh cột bay theo gió, và gió kẻ những vệt trên mặt nước quanh bạn, thổi càng mạnh vệt càng nhiều.

Dùng thuốc nhuộm lên một thân tàu, buồng lái, nhà boong, ống khói hoặc xuồng cứu sinh thì sơn được nó, mỗi mô-đun một phần thuốc: các màu xanh dương cho màu xanh hải quân, trắng và xám nhạt cho màu trắng, đỏ, cam, hồng và hồng sẫm cho màu đỏ, xanh lá và xanh nõn chuối cho màu xanh lá, đen và xám cho màu đen, còn nâu hoặc vàng thì trả lại gỗ đánh véc-ni. Thân tàu nhận màu ở phần trên mặt nước, với một dải viền nổi bật ở mớn nước; các nhà nhận màu ở tường, với đường viền hợp màu. Lớp sơn chống hà, mặt boong và đồ đồng thau thì giữ nguyên.

Dưới boong, thuyền có thể có các phòng. Thân rộng 5 và 7 khối có các khúc rỗng: các [[HollowHull|đoạn khoang]], một [[HullBulkhead|vách ngăn]] để bịt mỗi đầu khoang, và một [[HullCompanion|cầu thang boong]] có cửa sập mở và thang đưa bạn xuống rồi lên lại. Khoang cao 2 khối: đi lại trong đó, xây trong đó, kê giường, rương hoặc làm phòng máy. Không khí nó giữ lại làm thuyền nổi cao như một thân đặc, và sống thuyền nặng bên dưới giữ thuyền thẳng đứng. Nước không vào qua cửa sập, nhưng một lỗ thủng dưới mớn nước sẽ làm ngập khoang.

Ngoài biển khơi, sóng lừng chạy dưới thân thuyền: thuyền nhấp nhô, chúi và lắc theo nó, thuyền nhỏ nhiều hơn tàu lớn, và còn nhiều hơn nữa khi mưa bão; ao và vịnh hẹp thì vẫn lặng. Thuyền đang chạy hắt bụi nước ở mũi và để lại phía sau một vệt bọt tan dần. Bạn nghe tiếng nước vỗ mạn, và thân thuyền gỗ kẽo kẹt khi chòng chành.

Tàu lớn được dựng từ các thân rộng 9 khối: một [[GreatBow|mũi lớn]], các đoạn [[GreatHull|thân lớn]] và một [[GreatStern|đuôi lớn]], còn dưới boong là các [[GreatHollowHull|đoạn khoang lớn]], một [[GreatBulkhead|vách ngăn lớn]] và một [[GreatCompanion|cầu thang boong lớn]], với khoang cao 3 khối. Trên boong của chúng:

- [[PassengerDeck|Boong hành khách]], rộng bảy khối và dài năm khối, chồng lên mái của cái bên dưới: hai hoặc ba cái làm thành các tầng của một tàu khách. Một [[ShipBridge|đài chỉ huy]] ở trên cùng là chỗ cầm lái, hai cánh vươn ra tới mạn tàu.
- [[DeckCrane|Cần cẩu boong]]: dùng nó bằng tay không và nó nhấc những gì thùng chứa gần nhất trên bờ đang giữ (một chiếc rương trên bến, trong vòng 10 khối bề ngang và 9 khối bề sâu) sang thùng chứa gần nhất trên tàu, nhiều chừng nào vừa chừng ấy; lén và dùng nó để đưa hàng trở lại bờ. Cần của nó vươn ra, móc hạ xuống lấy hàng rồi đưa sang; nó bận vài giây.
- [[SternRamp|Cầu dốc đuôi]] dựng ở đuôi tàu như một cánh cửa. Dùng nó để hạ xuống: đầu dốc đặt lên bến hoặc bờ phía sau, hoặc treo trên mặt nước. Lái xe lên dốc, dừng trên boong, và chiếc xe đi cùng tàu tới bất cứ đâu cho tới khi bạn lái nó xuống. Dùng cầu dốc lần nữa để nâng lên, nếu không có gì cản.

*ferry* và *liner* được dựng như vậy: */vehicle spawn ferry*, */vehicle spawn liner*.

## Dưới biển

Tàu ngầm được dựng từ các thân chịu áp, rộng 5 và sâu 5 khối: một [[PressureBow|mũi tàu ngầm]], các đoạn [[PressureHull|thân chịu áp]], một [[PressureStern|đuôi và chân vịt tàu ngầm]] để khép lại, và ở giữa là các [[BallastTank|két dằn]]. Mỗi đoạn chứa một căn phòng rộng 3 và cao 2 khối trên một sàn đầy pin; các đoạn nối đuôi nhau dùng chung căn phòng đó, còn két, mũi hoặc đuôi thì bịt nó lại. [[PortholeHull|Thân có cửa sổ]] cho bạn nhìn ra biển, [[ConningTower|tháp chỉ huy]] mang tháp lưng và cửa sập, và một [[HelmSeat|ghế lái]] đặt trên sàn phòng là chỗ cầm lái. Tời của nó, tức là lõi, đặt trên boong.

- **Lặn.** Khi cầm lái, Lén bơm nước vào két dằn: tàu nặng dần và chìm xuống. Nhảy xả két, và tàu nổi lên. Thả cả hai khi ở dưới mặt nước thì tàu giữ độ sâu: két tự lấy vào hoặc xả ra lượng cần thiết, và các cánh lặn giữ nó ở độ sâu lúc bạn thả phím. Trên mặt nước, két giữ nguyên như cũ.
- **Cửa sập.** Dùng tháp chỉ huy để mở hoặc đóng cửa sập của nó, phía sau tháp lưng, trên một chiếc thang dẫn xuống phòng. Nó không mở được dưới nước, và két không bơm nước khi nó đang mở: hãy đóng nó trước khi lặn.
- **Hít thở.** Không khí trong căn phòng đã đóng kín thì ở lại đó: thủy thủ thở được ở mọi độ sâu, và ngắm biển qua các cửa sổ.
- **Chân vịt.** Động cơ điện ở đuôi tàu bằng ba động cơ và đốt nhiên liệu của tàu; bánh lái thì bẻ hướng.
- **Đồng hồ.** Khi cầm lái, dòng chữ phía trên thanh nhanh cho biết độ sâu dưới mặt nước và két đầy đến đâu.
- Một [[Searchlight|đèn pha]] trên boong chiếu một luồng sáng mạnh ra phía trước khi tàu đang chạy, dưới nước vào mọi giờ và trên mặt nước vào ban đêm. Dùng nó để tắt hoặc bật.

[[DivingBell|Chuông lặn]] treo ở cần cẩu trên vách đuôi thuyền. Dùng nó để thả chuông theo dây cáp xuống cách đáy một khối, sâu nhất 24 khối, và dùng lần nữa để kéo lên. Chuông giữ không khí ở mọi độ sâu: bơi từ dưới vào trong để thở, hoặc leo xuống theo dây cáp.

*submarine* và *tender*, chiếc mang theo chuông lặn, được dựng như vậy: */vehicle spawn submarine*, */vehicle spawn tender*. Ở khu trưng bày, chúng nổi trên một cái hố đào đủ sâu để lặn.

## Bến cảng

Bến cảng được xây bằng [[QuayStone|đá bến]], viền bằng [[QuayEdge|mép bến]] dọc mặt nước, trên đó có các [[Bollard|cọc buộc tàu]] để neo đậu.

- **Buộc thuyền.** Dùng một [[MooringLine|dây neo]] lên thuyền, ở chỗ bạn muốn buộc, rồi lên một cọc buộc tàu hoặc một [[MooringBuoy|phao neo]] trong vòng 24 khối: một sợi dây nối chúng lại. Dây chùng khi thuyền nằm yên, và căng ra giữ thuyền trước gió, sóng và chính động cơ của nó. Dùng dây lần nữa lên thuyền, hoặc tay không lên cọc, để tháo và lấy lại dây. Một chiếc thuyền buộc được tới tám dây. Phá cọc hoặc phao thì các dây của nó đứt và rơi xuống đó.
- **Phao** được đặt xuống nước: phần nổi của chúng nhấp nhô theo sóng phía trên.
- [[LighthouseLantern|Đèn hải đăng]] sáng suốt, và ban đêm nó quét một luồng sáng vòng quanh mặt biển.
- [[Slipway|Triền tàu]] là một đường trượt bằng gỗ bôi mỡ: thuyền nằm trên đó trượt dọc theo nó, theo chiều nó được đặt, ra xa người đã đặt, rồi qua đầu triền xuống nước.
- [[ShipGantry|Giàn dựng tàu]] ở đầu một triền tàu, cạnh khối đầu tiên của triền hoặc cao hơn một khối, chỉ dựng thuyền, ngay trên triền, từ những gì bạn mang theo và các rương bên cạnh (ở chế độ Sáng tạo thì miễn phí), rồi để chúng trượt xuống nước.

Khu trưng bày phương tiện có một bến cảng dọc theo hồ nước của nó: một bến có thuyền buộc sẵn, một cái phao, một ngọn hải đăng ở cuối và một triền tàu có giàn dựng.

## Nghề biển

Biển cũng nuôi sống bạn:

- [[TrawlWinch|Giá kéo lưới]] ở đuôi thuyền, quay về phía trước: dùng nó bằng tay không để thả lưới, và dùng lần nữa để kéo lên. Khi lưới trải sau đuôi và thuyền đang chạy ngoài biển khơi, trên vùng nước sâu ít nhất 6 khối, cá biển (cá tuyết, cá thu) vào các rương và khoang trên thuyền: kéo càng nhanh và nước càng sâu thì càng được nhiều. Nó không bắt được gì khi thuyền đứng yên, trong ao và sông, hoặc trên vùng nông. *trawler* có sẵn một cái.
- [[CrabPot|Lồng bẫy cua]] dùng lên mặt nước thì chìm xuống đáy, và một cái phao đánh dấu nó. Dưới ít nhất 3 khối nước, nó từ từ đầy cua và tôm hùm; dùng cái phao để kéo lên, và lồng vẫn ở dưới đó, đã có mồi mới. Cá biển, cua và tôm hùm nấu được trong lò nung.
- [[TradePost|Văn phòng cảng]] là một chiếc rương phát các hợp đồng giao hàng: mỗi ngày, nó đầy những [[CargoCrate|thùng hàng]] gửi tới các văn phòng khác cách ít nhất 256 khối, ai cũng thấy như nhau. Đặt chúng vào văn phòng nơi chúng cần tới (chú thích của thùng cho biết ở đâu): nó trả bằng xu, càng xa càng nhiều. Một tuyến cần hai văn phòng, do người chơi đặt.
- [[Lifeboat|Xuồng cứu sinh]] dùng bằng tay không thì được hạ xuống cạnh con tàu của nó và thành một chiếc xuồng riêng, có động cơ gắn ngoài và ghế ngồi: lái nó vào bờ hoặc sang tàu khác, đưa nó về sát mạn, rồi dùng cái giá trống của nó để kéo nó trở lên tàu.

## Lái

Ngồi vào tay lái bằng nút phải, và rời nó bằng **Rời buồng lái** (F).

| Phím | Khi cầm lái |
|---|---|
| Đi tới, Đi lùi | Ga, tới hoặc lùi (chậm hơn) |
| Sang trái, Sang phải | Bẻ lái |
| Nhảy | Lên: bay cao bằng khí cầu, kéo cánh lên; trên xe, thứ không có gì để bay lên, thì là phanh |
| Lén / bay xuống | Xuống, bổ nhào |

Khi bạn lái, một dòng chữ phía trên thanh nhanh cho biết tốc độ, độ cao và nhiên liệu còn lại. Ở góc nhìn thứ ba, máy quay theo cả phương tiện.

Chiếc xe mà bánh không đỡ nổi, như hai bánh cùng một bên hoặc mỗi đầu một bánh, thì nằm trên thân: thân cọ xuống đất và xe hầu như không nhúc nhích. Dòng chữ phía trên thanh nhanh báo điều đó; hãy đặt bánh ở bốn góc.

Cánh nằm ngang vẫn nâng như thể hơi ngửa lên: một chiếc máy bay dựng phẳng cất cánh khi đã đủ nhanh. Kéo lên để bay lên sớm hơn.

## Trên phương tiện

Đi trên một boong đang di chuyển như trên mặt đất: bạn đi cùng nó, nó xoay dưới chân bạn và tầm mắt bạn xoay theo. Bước ra khỏi mép, hoặc để nó nghiêng quá, thì bạn trở lại thế giới, với tốc độ nó đang có.

## Va chạm

Phương tiện va càng mạnh thì càng vỡ nhiều, từ chỗ va vào trong:

- **Một cú tiếp đất hoặc va nhẹ** không làm vỡ gì.
- **Một cú va khá mạnh** làm các mô-đun hỏng: một [[IronIngot|thỏi sắt]] sửa được mỗi cái.
- **Một cú va mạnh** làm rời các bộ phận, thứ mềm trước: kính và len trước gỗ, gỗ trước sắt. Chúng nằm ở nơi rơi xuống: tháo chúng như mọi phương tiện, cả những gì trong rương của chúng.
- **Ở tốc độ tối đa**, các mô-đun vỡ tung thành [[HullPlate|tấm vỏ]], bốn tấm nung lại được một thỏi sắt, và bồn còn ergol thì nổ tung.

Người trên phương tiện cũng bị thương, và không sống sót qua những cú va mạnh nhất. Chân đáp chịu bớt một phần lực. Hai phương tiện đâm nhau thì chia nhau cú va, và chiếc nhẹ hơn chịu thiệt nhiều hơn. Khi cầm lái một con tàu, chuông báo cho biết lúc cần phanh. Phương tiện bị cắt đôi thì đi tiếp thành hai phương tiện, mỗi chiếc giữ tốc độ đang có.

Phương tiện gạt sang bên những ai đứng cản đường nó; nhanh hơn 6 khối mỗi giây thì nó còn làm họ bị thương, càng nhanh càng đau.

## Nên biết

- Phương tiện dừng lại ở nơi thế giới quanh nó chưa được tải, và đợi.
- Phương tiện trong thế giới được lưu cùng thế giới, đúng chỗ của nó.
