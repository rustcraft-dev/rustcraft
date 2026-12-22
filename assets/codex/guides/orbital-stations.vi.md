module: space
# Trạm quỹ đạo

Trạm là một căn cứ bay vòng quanh Trái Đất. Hãy xây nó trong không gian mở, cao tít phía trên mặt đất, bằng mọi khối của trò chơi; lập nó bằng một [[OrbitalCore|lõi quỹ đạo]], và từ đó nó đi theo quỹ đạo của mình, cùng mọi thứ bên trong, trong lúc bạn sống trên đó. Xem [[guide:living-in-space|Sống ngoài không gian]] về không khí và bộ đồ.

## Lập một trạm

1. Chế tạo một [[OrbitalCore|lõi quỹ đạo]] ở mặt đất: sắt, kính và đồng.
2. Bay lên không gian mở, qua khỏi Voûte và chưa tới vành đai tiểu hành tinh, rồi xây ở đó. Mọi thứ bạn muốn có trong trạm phải chạm vào lõi, mặt áp mặt, qua các khối khác: tường, sàn, rương, máy móc.
3. Nhấp chuột phải vào lõi. Màn hình **Lập trạm** hỏi tên và quỹ đạo, và cho biết với mỗi quỹ đạo một vòng kéo dài bao lâu, trạm đi nhanh thế nào và mỗi vòng nó ở trong bóng của Trái Đất bao nhiêu.
4. Nhấn **Lập**. Mọi khối nối với lõi đều vào trạm, cùng những gì các rương, lò nung và pin đang chứa. Bạn, những người chơi khác quanh đó và các con tàu bên cạnh đi cùng nó, với tốc độ đang có: dường như không có gì nhúc nhích, nhưng giờ bạn đã ở trên trạm.

Một trạm chứa tối đa 50 000 khối, trong vòng 256 khối quanh lõi ở mỗi phía. Ở nơi không lập được, màn hình nói vì sao: quá gần mặt đất, quá gần vành đai hoặc một hành tinh, không ở trong không gian mở, hoặc quá lớn.

## Ba quỹ đạo

- **Thấp**: một vòng tròn quanh Trái Đất đi qua nơi bạn đã lập trạm, gần với mặt phẳng xích đạo. Trạm càng thấp thì vòng quay càng ngắn.
- **Cực**: một vòng tròn qua cùng nơi đó và đi qua cả hai cực: nó thấy toàn bộ Trái Đất trôi bên dưới.
- **Cố định**: trạm quay cùng Trái Đất và ở yên trên cùng một chỗ mặt đất, ở mọi độ cao. Trên một Trái Đất không quay thì nó đứng im.

Phần thời gian trong bóng quan trọng với [[SolarPanel|tấm pin mặt trời]]: trạm nằm trong bóng của Trái Đất không lấy được gì từ chúng. Pin giúp nó vượt qua quãng đó.

## Sống trên trạm

Bên trong, trạm là thế giới bình thường: rương, lò nung, cây trồng, điện, tín hiệu và chế độ Kiến trúc sư đều dùng được như trên mặt đất. Không có gì nặng và không có không khí, như ở mọi nơi trong không gian mở: hãy bịt kín các phòng và làm đầy chúng, mặc bộ đồ khi ra ngoài, bay bằng jetpack. Trái Đất và mặt trời trôi qua khi trạm di chuyển: ở hầu hết quỹ đạo, Trái Đất che mặt trời trong một phần của mỗi vòng.

Phá lõi không làm trạm tan rã: nó vẫn ở trên quỹ đạo.

## Trọng lượng trên trạm: máy tạo trọng lực

[[GravityGenerator|Máy tạo trọng lực]] cho một phòng kín trọng lượng của mặt đất. Chế tạo nó từ sắt, đồng và một viên [[Battery|pin]], đặt nó vào tường của phòng, mặt quay vào trong, và cấp điện cho nó.

- Trọng lượng của nó luôn kéo xuống dưới, dù trạm đi hướng nào: hãy xây sàn, đừng xây tường để đứng lên.
- Nó lấy 2 kW cho mỗi 1 000 ô của căn phòng. Cấp thiếu thì phòng nhẹ hơn theo tỉ lệ; không cấp thì không nặng gì.
- Phòng phải kín: mở một cánh cửa hoặc phá một bức tường, và phòng không còn trọng lượng cho tới khi được đóng lại. Trong trạm, một căn phòng có thể lớn tới 32 768 ô, gấp tám lần mức cho phép trên mặt đất hay trong không gian mở: một sảnh lớn, một hangar.
- [[GravityCrystal|Pha lê trọng lực]] ở gần vẫn mạnh hơn nó. Người chơi, con vật và vật phẩm rơi đều cảm thấy nó; màn hình cho biết bạn nặng bao nhiêu ở nơi trọng lượng kém mặt đất.

## Hangar

Hangar cho tàu ra vào mà không mất không khí.

- **Tấm cửa hangar** ([[HangarPanel|tấm cửa hangar]]) làm thành cánh cửa. Các tấm ghép mặt với nhau là một cửa, dù to nhỏ thế nào, tới 1 024 tấm. Tín hiệu ở bất kỳ tấm nào, từ cần gạt, nút bấm hay dây, thu tất cả lại cùng lúc: tấm đã thu là một khung mảnh mà người chơi, tàu và không khí đi qua được. Khi hết tín hiệu, cửa trở lại, nhưng không bao giờ đè lên người chơi hay con tàu: nó đợi tới khi lối đi trống.
- **Màn không khí** ([[HangarCurtain|màn không khí]]) giữ không khí. Nối chúng vào một mạng điện như mọi máy: có điện, mỗi khối là một tấm ánh sáng mờ giữ không khí của phòng ở trong, còn người chơi, tàu và vật phẩm thì đi qua. Không có điện, hoặc bị tín hiệu dừng, màn chỉ là một lỗ hở. Mỗi khối lấy 100 W.

Hãy dựng một bức tường màn không khí ngay phía trong cửa: mở các tấm ra, và hangar giữ được không khí trong lúc con tàu bay qua màn. Đóng chúng lại trước khi mất điện.

## Sợi Chỉ

Trạm cố định treo trên cùng một chỗ mặt đất suốt ngày: một dây cáp có thể nối hai nơi đó, gọi là Sợi Chỉ, thấy được từ mặt đất, từ không gian và từ trạm.

- Đặt một [[OrbitalAnchor|neo quỹ đạo]] bên trong một trạm cố định, và một [[GroundAnchor|neo mặt đất]] trên mặt đất ngay bên dưới, trong vòng 32 khối bề ngang quanh chỗ trạm treo phía trên. Đặt cái nào trước cũng được: cái thứ hai sẽ kéo căng dây cáp, một vệt sáng từ mặt đất lên trạm.
- Neo mặt đất cần bầu trời trống: không có khối nào phía trên cho tới đỉnh thế giới, vì dây cáp đi thẳng lên qua không khí. Nó chỉ bám được trên mặt đất của Trái Đất, không phải trên trời hay ở thế giới khác.
- Một trạm giữ một sợi chỉ, và một neo mặt đất giữ một trạm. Trạm bay vòng quanh Trái Đất thì không giữ sợi nào: dây cáp của nó sẽ quét qua mặt đất.
- Đặt ở nơi không có trạm cố định nào treo phía trên, neo mặt đất cho biết trạm gần nhất ở đâu. Phá một trong hai neo thì sợi chỉ biến mất cho tới khi neo được đặt lại.
- Neo quỹ đạo đã tính giá của cả sợi cáp: một lõi quỹ đạo, các khối kim cương và khối sắt.

Khi dây cáp đã căng, nó chuyên chở:

- Nhấp chuột phải vào một trong hai neo và một cabin leo theo Sợi Chỉ lên trạm, hoặc xuống mặt đất, trong khoảng nửa phút, qua bầu trời và không gian mà không có màn hình tải nào. Những người chơi đứng trên hoặc ngay cạnh neo đi cùng, tối đa năm người một cabin.
- Không ai xuống giữa đường: cabin giữ bạn lại và cho bạn không khí. Nó chậm lại ở nơi bầu trời nhường chỗ cho không gian và khi sắp tới, rồi mọi người được đặt đứng cạnh neo bên kia, hoặc trên neo nếu bên cạnh không có gì đỡ, không bị thương gì.
- [[ThreadDock|Bến Sợi Chỉ]] đặt áp vào một neo (lén để đặt một khối áp vào nó) là một chiếc rương hai phần. Những gì trong hai hàng trên cùng đi theo Sợi Chỉ, tới 64 vật phẩm mỗi giây, vào hàng cuối của các bến áp vào neo ở đầu kia, và ở lại đó: không có gì trong hàng ấy bị gửi trở lại. Khi bến ở đầu kia đã đầy, hoặc không có bến nào, hàng hóa đợi.

## Trở về

Rời trạm bằng cách bay ra ngoài, bằng jetpack hoặc bằng tàu, đủ xa các khối của nó: bạn trở lại không gian mở, vẫn di chuyển cùng trạm. Từ đó, xuống Trái Đất như từ mọi chuyến đi vào không gian. Để trở lại trạm, bay tới nó như tới một con tàu: khi đã gần, bạn lại ở trên trạm.
