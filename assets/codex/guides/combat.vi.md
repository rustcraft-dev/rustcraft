# Chiến đấu

Một đòn chỉ gây trọn sát thương khi vũ khí đã nạp lại. Hãy chờ giữa các cú vung, đánh lúc đang rơi để ra đòn chí mạng, và để giáp cùng khiên hứng những gì sinh vật trả lại. Mọi vũ khí được liệt kê ở [[page:weapons|trang vũ khí]], mọi món giáp ở [[page:armour|trang giáp]].

## Cận chiến

Nhấp chuột trái vào sinh vật trong tầm với để đánh nó. Kiếm, [[Spear|giáo]], chùy và [[Dagger|dao găm]] chỉ để đánh: chúng không phá được khối nào ngoài giường. Sát thương của một đòn được tính qua bốn bước:

1. **Sát thương của vũ khí**: 1 khi tay không hoặc cầm thứ không phải vũ khí, cộng 1 cho mỗi cấp Sắc bén.
2. **Hiệu ứng**: [[effect:Strength]] cộng 3 mỗi cấp, [[effect:Weakness]] trừ 2 mỗi cấp, không bao giờ dưới 1.
3. **Nạp đòn**: đòn đã nạp đầy gây trọn, đòn vung ngay chỉ gây một phần năm. Ở giữa, nó tăng theo bình phương mức nạp: nạp được một nửa thì gây 40%.
4. **Đòn chí mạng** nhân kết quả với 1,5. Mọi đòn đều gây ít nhất 1.

### Vũ khí và nạp đòn

Giữ nút thì bạn lại vung ngay khi vũ khí nạp xong. Đổi sang món khác thì nạp lại từ đầu. Tay không nạp trong 0,4 giây.

{{table combat.melee | Vũ khí | Sát thương | Nạp đòn | Sát thương mỗi giây | Mòn mỗi đòn | Độ bền | Không có | Không bao giờ mòn}}

Kiếm gây 4, rìu 6 và các dụng cụ khác 2, cộng 1 nếu bằng đá hoặc đồng thiếc, 2 nếu bằng sắt và 3 nếu bằng kim cương; gỗ và vàng không cộng gì. Cuốc chim đại diện cho cả xẻng và cuốc xới, vốn đánh như nhau.

### Đòn chí mạng

Một đòn đã nạp ít nhất 90% trong lúc bạn **đang rơi** (ở trên không, đi xuống, không bay cũng không bơi) là đòn chí mạng: **x1,5 sát thương**. Hãy nhảy lên, rồi đánh khi đang rơi xuống.

### Đòn quét

Một nhát kiếm đã nạp ít nhất 90% khi bạn đứng **trên mặt đất** còn quét rộng: mọi sinh vật khác trong vòng 2 khối quanh mục tiêu, và ở phía trước bạn, chịu một phần ba sát thương (ít nhất 1).

### Tầm với và đẩy lùi

- Bạn với tới sinh vật cách mắt mình **3 khối**, hoặc **5 với giáo**.
- Một đòn đầy hất sinh vật lùi lại với 6 khối mỗi giây, đòn vội thì chỉ một nửa. Chùy hất xa gấp 2,2 lần.
- Sinh vật vừa trúng đòn thì 0,5 giây sau mới bị thương lại được, và động vật bị đánh sẽ bỏ chạy trong 5 giây.
- Đòn đánh lên người chơi khác được xét ở vị trí mà màn hình của bạn hiển thị, lùi lại tối đa 300 ms: ping không khiến bạn đánh hụt người mà bạn đã đánh trúng trên màn hình. Còn việc người đó có bị thương, có đỡ bằng khiên hay vẫn đang miễn nhiễm sau một đòn thì xét theo hiện tại, và người đã kịp nấp sau tường hoặc ra khỏi tầm thì không trúng.
- Đòn được máy chủ xác nhận làm hình ảnh khựng lại một thoáng, lâu hơn với đòn chí mạng, khi đánh rơi khiên hoặc khi đánh gục, và tóe tia ở phía bị đánh: trắng, vàng với đòn chí mạng, xanh dương khi bị khiên chặn, mảnh gỗ khi khiên bị đánh rơi. Đòn bạn hứng chịu hiện hướng của nó bằng một vệt đỏ quanh tâm ngắm. Mỗi vũ khí rít lên khi vung và để lại vệt lưỡi theo màu đội của bạn, còn tiếng đòn thì tùy loại giáp nó trúng.
- Vỏ cây của [[mob:Stumpling]] đỡ được đòn từ phía trước. Rìu gạt thế thủ của nó ra trong 4 giây, và rìu gây cho nó gấp 1,5 lần sát thương.

### Độ mòn của vũ khí

Mỗi đòn trúng làm kiếm, chùy hoặc [[Dagger|dao găm]] mòn 1, và mọi dụng cụ khác mòn 2: rìu hay cuốc chim dùng làm vũ khí thì mòn nhanh gấp đôi. Giáo và rìu ném không bao giờ mòn. Sửa vũ khí đã mòn ở [[Anvil|đe]] (xem [[page:enchanting|phù phép và đe]]).

## Kiếm giao nhau

Luật /gamerule combat quyết định cách người chơi đấu với nhau: **crossed** (kiếm giao nhau, mặc định) hoặc **classic** (cổ điển). Mọi điều ở trên là luật cổ điển; với kiếm giao nhau, luật mà mọi thế giới dùng trừ khi người điều hành đặt classic, vũ khí chiến đấu như sau.

### Nhịp đòn

- Không có đòn vội: một cú nhấp chỉ đánh khi vũ khí đã nạp xong, và luôn gây trọn sát thương. Nhấp sớm tối đa 0,15 giây thì cú nhấp được giữ lại và đánh ngay khi có thể.
- Thước nạp đòn dưới tâm ngắm chuyển **vàng** khi vừa đầy, trong 0,25 giây: một đòn ra trong khung vàng này thì nối đòn. Đòn nối thứ ba là **đòn kết**: nó lấy đà 0,12 giây, đối thủ nhìn thấy được, hất xa gấp đôi và lên cao, gây choáng lâu hơn, và đòn kế tiếp của bạn phải chờ thêm 0,2 giây.
- Một đòn trên không sau 0,25 giây rơi hoặc nhảy là **đòn trên không**: x1,25 sát thương. Không còn đòn chí mạng khi nhảy.

### Đòn giữ

Giữ nút 0,26 giây để bắt đầu nạp đòn giữ của vũ khí; ai cũng thấy lưỡi rực vàng. Thả ra sau 0,44 giây nạp, tức giữ 0,7 giây tất cả, thì nó đánh, khi vũ khí đã nạp xong (xem Kho vũ khí bên dưới; kiếm thì **đâm lao**: một bước đấu kiếm dài một khối rưỡi sát mặt đất, rồi một đòn nặng, x1,35 sát thương, hất đi 8 khối mỗi giây, 45 tư thế; thả ra khi đang trên không thì cú đâm lao bị bỏ). Thả sớm hơn thì chỉ có đòn đầu tiên được tính. Giơ thế thủ khi đang nạp là **đòn nhử**: nó tốn của bạn 15 tư thế.

Trong lúc nạp, bạn đi với khoảng hai phần ba tốc độ, trừ khi cầm giáo. Vũ khí thu về trong tay và thước dưới tâm ngắm đầy dần màu hổ phách; nạp xong, thước chuyển vàng, vũ khí rung lên và có tiếng cách. Khi cú nhấp của bạn đang phá khối bạn nhắm, như rìu chặt cây, thì bạn đang đào và không nạp gì cả.

### Thế thủ và đỡ đòn

- Giữ nút sử dụng khi cầm kiếm, giáo hoặc dao găm mà tay phụ không có khiên để giơ **thế thủ**: lên ngay lập tức, nó **giảm một nửa sát thương** của mọi đòn từ nửa phía trước bạn, những đòn đó không làm bạn choáng, và bạn đi với một phần ba tốc độ. Nó không chặn được tên bắn.
- Thế thủ giơ lên **0,17 giây trở xuống** trước đòn là **đỡ hoàn hảo**: vẫn chịu một nửa sát thương, nhưng không mất tư thế, kèm chớp vàng và tiếng chuông, và kẻ đánh bạn loạng choạng trong 0,6 giây. Đòn kế tiếp của bạn lên kẻ đó trong vòng 1,1 giây là **đòn phản kích**: x1,5 sát thương.
- Khiên chặn toàn bộ sát thương. Nó cũng giơ lên ngay, và mất ít tư thế hơn một nửa. Đỡ hoàn hảo bằng khiên không làm ai loạng choạng, nhưng gửi mũi tên về đúng nơi nó tới.
- Với sinh vật cũng vậy, thế thủ giảm một nửa đòn và khiên chặn hẳn; đỡ hoàn hảo khiến sinh vật phải chờ mới đánh lại được.

### Tư thế

Tư thế của bạn có 100 điểm, hiện dưới thước nạp đòn khi chưa đầy. Mỗi đòn mà thế thủ hứng đều rút bớt nó: 18 với đòn thường, 30 với đòn kết, 45 với đâm lao, 35 với cú bổ, 40 với cú bổ nhào hoặc đòn nặng của sinh vật; rìu rút gấp 1,6 lần, còn khiên chỉ mất một nửa. Hai cú bổ của rìu phá một thế thủ đầy: không vũ khí nào khác làm được bằng hai đòn. Nó hồi 28 mỗi giây sau 0,9 giây không thủ. Về 0 thì **thế thủ bị phá**: bạn loạng choạng 0,95 giây, một đòn trúng bạn trong vòng 1,3 giây là đòn phản kích, và tư thế trở lại mức 55. Điều này thay cho 5 giây khiên bị đánh rơi.

### Choáng khi trúng đòn

Người chơi bị người chơi khác đánh trúng không có khoảnh khắc miễn nhiễm nào: thay vào đó họ **bị choáng**, 0,23 giây sau đòn thường, 0,52 giây sau đòn kết và 0,48 giây sau đòn giữ. Khi choáng hoặc loạng choạng, họ không đánh, thủ hay trượt được, và di chuyển chậm. Mỗi đòn trong chuỗi gây ít hơn đòn trước 15 % (x0,85, x0,72...), cho tới khi mục tiêu chạm đất lại và hết choáng. Đòn của sinh vật, cú rơi và lửa vẫn để lại một khoảnh khắc miễn nhiễm.

### Đẩy lùi sống động

- Một đòn **cộng** lực đẩy của nó vào chuyển động sẵn có của bạn thay vì thay thế: chạy vào đối thủ làm giảm bớt lực đẩy, còn một đòn nối tiếp trên không thì hất xa hơn. Đòn thường hất đi hơn một khối một chút (khoảng một khối và một phần tư), đòn kết khoảng chín khối. Lén không còn giảm một nửa nữa.
- Khi bị hất, giữ một hướng để bẻ cú hất: cùng chiều thì bạn bay xa thêm một phần năm, ngược chiều thì ngắn đi một phần năm, ngang thì lệch nhẹ về phía đó.
- **Tiếp đất chuẩn**: khi bị hất, nhấn phím trượt và lăn dưới 0,22 giây trước khi chạm đất thì bạn bật dậy ngay bằng một cú lăn, theo hướng bạn giữ, hết choáng, chuỗi đòn kết thúc và 0,22 giây không ai chạm được. Không cần bảo vệ gối. Nó cũng giảm một nửa cú rơi, nhưng không phải trong Con Đèo, nơi không gì làm nhẹ được cú rơi.
- **Đập vào tường**: bị hất vào tường nhanh hơn 6,5 khối mỗi giây (đòn kết, đòn giữ, chùy), bạn đập bẹp vào đó giữa bụi và mảnh vụn: gục 0,65 giây, không cử động hay đánh được, và đòn kế tiếp bạn chịu trong vòng 1,1 giây là đòn phản kích. Sinh vật bị đòn của bạn hất vào tường cũng đập bẹp: chúng nằm yên một lát và chịu x1,5 từ đòn kế tiếp của bạn.

### Đòn theo đà

- **Đà**: đòn đánh khi đang chạy vào đối thủ thì mạnh hơn và hất xa hơn, tới 30 %: đi bộ thì không được gì, càng lao nhanh về phía nó càng được nhiều, và trọn vẹn từ 16 khối mỗi giây (trượt xuống dốc, cú lao vút của Cánh Bão Tố, cú đu của móc câu). Đòn trong vòng 0,4 giây sau một cú đạp tường được ít nhất 15 %. Đòn được thêm từ 10 % trở lên nổ tung thành tàn lửa ấm với tiếng thịch nặng hơn. Cú đâm lao của kiếm đã là bước riêng của nó và không được thêm gì.
- **Né**: trên mặt đất, cầm kiếm, rìu, giáo, chùy hoặc dao găm, phím trượt và lăn đưa bạn bước 3 khối (2 với dao găm) theo hướng bạn giữ, hoặc lùi lại nếu không giữ gì, và không đòn nào của người chơi chạm được bạn trong 0,15 giây. Bạn né được từ thế thủ, nhưng không khi đang choáng, và cứ 0,65 giây mới được một lần. Chạy nhanh rồi nhấn phím thì vẫn là trượt, nếu bạn đeo Giáp ống trượt. Không cần phụ kiện; nơi nào cấm trượt thì cũng cấm né.
- **Quét chân**: trượt vào một người chơi sẽ quét ngã họ, mỗi cú trượt một lần: 2 sát thương, bị nhấc lên và choáng 0,4 giây.
- **Bổ nhào**: trên không, cao hơn mặt đất ít nhất một khối rưỡi, giữ lén và nhấp với vũ khí cận chiến: bạn lao thẳng xuống với 24 khối mỗi giây. Nơi bạn đáp, một sóng xung kích rung chuyển mọi người chơi và sinh vật trong vòng 2,8 khối: x1,2 sát thương vũ khí của bạn (7 với kiếm sắt), rút 40 tư thế của thế thủ, choáng 0,56 giây, hất lên và ra xa. Không thế thủ nào đỡ hoàn hảo được nó. Sau đó bạn mất 0,26 giây để hồi lại, không đánh, thủ hay né được. Nhảy từ đất bằng thì quá thấp để bổ nhào.

### Kho vũ khí

Mỗi vũ khí có đòn chạm, đòn giữ, cú bổ nhào và nút sử dụng riêng:

- **Kiếm**: nhẹ, nhẹ, đòn kết; giữ thì đâm lao. Một đòn đầy trên mặt đất còn quét những người chơi cạnh mục tiêu và ở phía trước bạn: mỗi người chịu một phần ba.
- **Rìu**: giữ thì ra **cú bổ** (x1,25 sát thương, 35 tư thế, 56 tính cả sức nặng của rìu): hai cú phá một thế thủ đầy. Cú bổ nhào của nó là một cú nện đất, rút thế thủ như các đòn khác của nó. Nút sử dụng thì **móc** thay vì thủ: thế thủ hoặc khiên đang giơ trước mặt bạn bị kéo lệch đi trong 1,5 giây, mỗi 2,5 giây một lần.
- **Giáo**: đòn chạm với tới 5 khối; giữ thì **xung phong**, sát thương tăng theo tốc độ bạn lao tới đối thủ, tới gấp đôi ở 13 khối mỗi giây (thêm một nửa khi chạy nhanh). Cú bổ nhào của nó là **cú lặn**: x1,5 sát thương trong vòng 2 khối. Thế thủ dài của nó đẩy lùi kẻ đánh vào.
- **Chùy**: đòn chậm, hất xa gấp 2,2 lần; giữ thì gây **địa chấn**, rung chuyển mọi người chơi và sinh vật trong vòng 3 khối quanh chân bạn (x0,8 sát thương, hất lên), chỉ khi ở trên mặt đất. Cú bổ nhào của nó càng từ cao càng **nghiền** mạnh: +10 % mỗi khối rơi quá một khối rưỡi, tới gấp đôi. Nó không có thế thủ (khiên thì vẫn giơ được), nhưng đứng vững suốt cú vung: từ lúc nạp tới 0,35 giây sau đòn, các đòn bạn chịu vẫn đau nhưng không làm choáng cũng không hất được bạn.
- **[[Dagger|Dao găm]]**: nhanh (0,3 giây), nhẹ, và **mạnh gấp đôi khi đâm sau lưng**: một đòn trong vòng 60° so với chính sau lưng đối thủ. Giữ thì nó **được ném đi**: x1,5 sát thương nơi nó trúng, và nó rơi xuống đó nguyên vẹn, để nhặt lại. Cú bổ nhào của nó giống kiếm, và cú né của nó bước 2 khối.
- **Khiên cầm trên tay**: chạm thì **thúc khiên**: ít sát thương, một cú đẩy, và đối thủ loạng choạng 0,25 giây.
- **Tay không**: chạm thì **xô**: 1 điểm và một cú đẩy mạnh, đủ để hất đối thủ khỏi mép.

### Cho khán giả

- **Thanh tay đôi**: khi hai người chơi đã trao đòn trong vòng 8 khối của nhau suốt 3 giây, không có ai khác xen vào, các thanh hiện ở đầu màn hình: tên, máu và tư thế của mỗi người, cùng số đòn đã nối (từ 2, cách nhau không quá 1,5 giây). Chúng biến mất 4 giây sau lần trao đòn cuối. Bạn thấy trận tay đôi của mình, nếu không thì trận của người bạn đang xem, nếu không nữa thì trận gần nhất trong vòng 32 khối.
- **Khoảnh khắc nổi bật**: một dòng bên trái màn hình trong 4 giây cho biết ai đã làm gì với ai: một cú đỡ hoàn hảo được đáp bằng phản kích trong vòng 1,5 giây, một thế thủ bị phá, một cú đập vào tường, một cú bổ nhào, và một cú hất khỏi sàn (người chơi bị đánh khỏi mép và rơi 4 khối). Bạn thấy những khoảnh khắc có mình, của người bạn đang xem, và trong vòng 32 khối.
- **Camera tay đôi**: khi camera khán giả của một mini-game theo một người đang đấu tay đôi, nó lấy khung cả hai đấu thủ từ bên hông, tiến lại gần một lát sau cú đỡ hoàn hảo, và quay chậm ở đòn kết liễu.
- **Xem lại cú hạ gục**: bị người chơi khác hạ, bạn xem lại 3 giây cuối qua mắt họ trước màn hình chết. Nhảy hoặc nhấp để bỏ qua.
- **[[mob:TrainingDummy|Hình Nộm Tập]]**: một hình nộm từ trứng triệu hồi của nó, ở chế độ Sáng tạo, không bao giờ ngã và cho bạn biết phía trên thanh nhanh sát thương của mỗi đòn và đòn đó giữ nhịp khung vàng ra sao. Lén và nhấp chuột phải vào nó để nó đánh trả chậm rãi, cho bạn tập thủ và đỡ.
- **Tay đôi**: trong phòng chờ của Cái Lồng, tùy chọn **Luật: Tay đôi** biến ván hai người thành trận tay đôi với kiếm giao nhau: thắng 2 trong 3 hiệp, không có đẩy lùi để rơi và không có trung tâm để chiếm, máu không tự hồi, và hiệp thuộc về người cuối cùng còn đứng, hoặc hết giờ thì về người còn nhiều máu hơn. Bảng bên cạnh đếm số trận tay đôi mỗi người đã thắng.

## Vũ khí tầm xa

Giữ nút sử dụng (chuột phải) để kéo, thả ra để bắn.

### Cung

[[Bow|Cung]] căng hết cỡ sau 1 giây; thả trước 0,15 giây thì không bắn gì. Mũi tên bay nhanh tới 42 khối mỗi giây và rơi theo đường cong. Mỗi cấp Lực cung cộng 1 sát thương. Mỗi phát tốn một [[Arrow|mũi tên]] và làm cung mòn 1. Khi đang kéo cung, bạn đi với 40% tốc độ.

{{table combat.arrows | Độ căng | Sát thương mũi tên}}

### Nỏ

[[Crossbow|Nỏ]] mất 1,25 giây để nạp và chỉ bắn khi đã nạp đầy. [[Bolt|Tên nỏ]] luôn gây **11 sát thương** và xuyên qua 2 sinh vật trước khi dừng ở con thứ ba.

### Rìu ném

[[ThrowingAxe|Rìu ném]] được vung ra sau tới 0,6 giây rồi ném đi: 4 sát thương khi ném nhanh, 8 khi ném hết sức. Nó rơi xuống đất nguyên vẹn, để nhặt lại. Khi cận chiến, nó gây 5 với nhịp của một chiếc rìu.

### Thuốc ném

[[SplashPoisonPotion]], [[SplashSlownessPotion]] và [[SplashWeaknessPotion]] được ném như rìu ném (0,6 giây cho cú ném hết sức) và vỡ tung nơi chúng rơi. Bản thân chúng không gây sát thương: mọi người trong vòng 4 khối nhận hiệu ứng, trọn vẹn ở tâm và một nửa ở rìa. Xem [[page:alchemy|giả kim]].

Mũi tên, tên nỏ và rìu ném trúng cả người chơi lẫn sinh vật, và khiên chặn được chúng. Ở chế độ sáng tạo, bắn không tốn đạn.

## Khiên

Giữ nút sử dụng để giơ [[Shield|khiên]]. Mất 0,25 giây để giơ lên, và khi đang giơ bạn đi với nửa tốc độ và không chạy nhanh được.

- Nó chặn mọi đòn và phát bắn từ **nửa phía trước** bạn, tính theo mặt phẳng ngang.
- Nó mòn bằng số sát thương nó chặn (ít nhất 1 mỗi đòn): tổng cộng 336 điểm.
- Cú lao của [[mob:Roller]] hoặc đòn của [[mob:EmberMother]] đánh rơi nó trong 5 giây.
- Nó chỉ có tác dụng khi **cầm trên tay**: tay chính, hoặc **tay phụ** khi tay chính cầm kiếm, rìu, giáo, chùy, dao găm hoặc không cầm gì, nên bạn có thể vừa đánh vừa đỡ. Để ở chỗ khác trên thanh nhanh thì nó không làm gì.
- Không giơ được khiên khi đang cưỡi, đang kéo cung hoặc đang cầm thức ăn.

## Giáp

Mỗi điểm giáp hấp thụ **4%** của một đòn. Mỗi cấp Bảo vệ trên bất kỳ món nào thêm 1%. Điểm giáp tính tối đa 20, và tổng không bao giờ vượt 90%. Phần hấp thụ lẻ dưới một điểm được dồn sang đòn sau, nên về lâu dài mức giảm là chính xác.

{{table combat.armour | Vật liệu | Mũ giáp | Áo giáp | Quần giáp | Giày | Trọn bộ | Hấp thụ | Da | Đồng thiếc | Sắt | Kim cương}}

Trọn bộ kim cương với Bảo vệ III trên cả bốn món hấp thụ 76 + 12 = 88% của một đòn.

### Độ bền

Mỗi đòn được giáp giảm bớt làm mọi món bạn đang mặc mòn 1.

{{table combat.durability | Vật liệu | Mũ giáp | Áo giáp | Quần giáp | Giày | Da | Đồng thiếc | Sắt | Kim cương}}

### Những gì giáp không giảm được

Giáp hấp thụ đòn đánh và đồ ném của sinh vật, mũi tên, lửa và dung nham. Nó **vô ích** trước cú rơi, việc rơi khỏi thế giới, chết đuối, chết đói và chất độc. Xem [[guide:health|máu và cơn đói]].

## Sinh vật thù địch và độ khó

Độ khó của thế giới thay đổi sức đánh của kẻ thù. Ở **Hòa bình** thì không có kẻ thù nào. **Dễ** giảm khoảng một nửa đòn (một nửa, cộng 1), **Khó** thêm một nửa nữa. Dưới lòng đất, kẻ thù sinh ra ở Vùng Sâu mạnh gấp 1,5 lần và kẻ sinh ra ở Lò Nung mạnh gấp đôi, trước khi tính độ khó (xem [[guide:depths|vùng sâu]]).

{{table combat.strikes | Sinh vật | Dễ | Bình thường | Khó}}

Đây là sát thương của một đòn trên mặt đất, tính bằng điểm máu (2 điểm mỗi trái tim), trước khi tính giáp. Mọi sinh vật được mô tả ở [[page:creatures|trang sinh vật]].

## Kinh nghiệm

Sinh vật bạn giết để lại một quả cầu kinh nghiệm. Chỉ kẻ thù, [[mob:Mossback]] và cá mới cho: các động vật khác và dân làng thì không. Kẻ thù sinh ra ở Vùng Sâu cho gấp 1,5 lần, ở Lò Nung gấp đôi.

{{table combat.experience | Sinh vật | Kinh nghiệm}}

Tiêu kinh nghiệm ở [[EngravingTable|bàn khắc]] và [[Anvil|đe]].

## Cưỡi ngựa ra trận

Khi bạn cưỡi [[mob:Horse|ngựa]], [[mob:Donkey|lừa]] hoặc [[mob:Mule|la]], con vật cưỡi chịu một nửa mỗi đòn mà sinh vật nhắm vào bạn, làm tròn lên, và bạn chịu phần còn lại: đòn 3 làm con vật mất 2 và bạn mất 1. Không giơ được khiên khi ngồi trên yên. Xem [[guide:animals|thuần hóa, sinh sản và cưỡi]].
