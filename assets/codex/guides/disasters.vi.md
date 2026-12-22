module: rustcraft:disasters
# Thiên tai

Ba thiên tai có thể giáng xuống thế giới: lốc xoáy, núi lửa phun trào và sóng thần. Chúng phá mặt đất thật sự, và những gì chúng để lại thì ở lại: một vệt cây đổ, một ngọn núi mới, một bãi cát tràn sâu vào đất liền. Hiện giờ chỉ người điều hành mới gọi được chúng, bằng */disaster*.

## Gọi một thiên tai

- */disaster tornado*, */disaster eruption*, */disaster tsunami*: gọi một thiên tai ở phía trước bạn. Lốc xoáy hình thành cách khoảng 140 khối, núi lửa khoảng 120.
- *[power]*: sức mạnh, từ 1 đến 5, mặc định 3. Sức mạnh của lốc xoáy là cấp của nó, EF1 đến EF5.
- *[distance]*: cách bao xa về phía trước, tính bằng khối.
- *[seconds]*: bắt đầu từ giây thứ bao nhiêu, để xem ngay một thời điểm về sau.
- */disaster list*: những gì đang hoành hành, đã đi được bao nhiêu và cách bao xa.
- */disaster stop*: làm yên mọi thiên tai ngay lập tức. Dung nham nguội đi, biển về lại mực cũ, và những gì đã vỡ thì vẫn vỡ.

Nhiều nhất ba thiên tai hoành hành cùng lúc. Một thanh ở đầu màn hình nêu tên cái gần nhất. Thế giới không có mô-đun thiên tai thì từ chối lệnh này.

## Mỗi thiên tai gồm năm hồi

Mỗi thiên tai đi qua điềm báo, trỗi dậy, đỉnh điểm, suy tàn và vết sẹo, tức là hậu quả của nó. Bầu trời tối sầm phía trên, mặt đất rung ở gần, và bạn nghe nó đến từ rất xa.

## Lốc xoáy

- Điềm báo: mây hạ thấp và xoay tròn trên nơi nó sắp hình thành.
- Nó chạm đất và tiến ngược về nơi bạn đã gọi, lướt qua bên cạnh bạn.
- Gió xé những gì nó chạm tới, thứ yếu nhất trước: lá, cây cỏ và kính, rồi gỗ và đất. Ở EF4 và EF5 nó bóc cả đá. Nó cạo sạch cỏ trên đường đi.
- Những gì bị xé bay quanh vòi rồng rồi rơi xuống xa hơn, thành những đống khối.
- Nó hút người chơi và sinh vật về phía lõi rồi hất lên trời. Hãy tránh đường nó đi.

## Núi lửa phun trào

- Điềm báo: mặt đất ầm ì và những khe nứt magma rực sáng ở nơi núi lửa sắp mọc lên.
- Một vụ nổ mở miệng núi và bắn tung các khối, rồi ngọn núi phồng lên, bằng bazan và [[Cinder|xỉ]], với miệng núi lửa trên đỉnh.
- Ở đỉnh điểm, một cột tro bốc lên, sét đánh bên trong nó, bom magma rơi như mưa xung quanh, và những dòng sông dung nham chảy xuống sườn. Dung nham chạm nước thì thành hắc diện thạch.
- Các dòng tro nóng ào xuống sườn núi: chúng thiêu lá, đốt khúc gỗ thành [[CharredLog|khúc gỗ cháy]], châm lửa những gì cháy được, và làm bỏng bất cứ ai chúng chạm tới.
- [[VolcanicAsh|Tro núi lửa]] rơi xuống vùng đất xung quanh và đọng lại trên đó.
- Trong vết sẹo, dung nham đóng vỏ thành bazan. Ngọn núi mới ở lại.

## Sóng thần

- Nó cần biển rộng: sâu ít nhất 6 khối trên 32 khối, trong vòng 300 khối. Nó tìm phía trước bạn trước, rồi khắp xung quanh. Không có biển rộng thì lệnh bị từ chối.
- Điềm báo: biển rút đi. Đáy biển phơi ra, xác tàu và thuyền nằm trên cát.
- Rồi con sóng ập vào bờ. Nó tràn lên các thung lũng, vòng qua các ngọn đồi, và phá những gì nó chạm tới: nước càng nhanh và càng sâu thì phá càng nhiều. Gỗ trôi theo nó.
- Trong sóng, bạn bơi và có thể chết đuối, và dòng nước cuốn bạn đi.
- Dòng rút kéo nước về biển. Trong vết sẹo, cát phủ lên vùng đất bị ngập, và nước đọng lại ở những chỗ trũng đủ sâu để giữ nó.

## Những gì chúng chừa lại

- Đá nền và các khối mà không vụ nổ nào phá được.
- Mọi thứ, khi luật *blast_breaking* tắt: lúc đó thiên tai không phá gì, dù núi lửa vẫn mọc lên.
- Rương và các vật chứa khác bị chúng phá thì rơi ra những gì đang chứa.
