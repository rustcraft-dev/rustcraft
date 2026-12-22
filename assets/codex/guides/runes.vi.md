module: rustcraft:magic
# Rune

Rune ê-te là những phiến đá khắc một phù văn phát sáng. Đeo một phiến ở ô phụ kiện kích hoạt của túi đồ và nhấn phím phụ kiện (V) để thi triển phép di chuyển của nó: một bước xuyên qua không khí, một cột sáng nâng bạn lên, hoặc một cây cầu ánh sáng trên khoảng không. Rune cầm trên tay không làm gì: nút phải đặt nó vào ô kích hoạt, nếu ô còn trống. Rune là phụ kiện: nó không bao giờ mòn, và nó nghỉ một lát trước khi thi triển lại được, ô của nó cạnh thanh nhanh cho thấy điều đó.

## Mảnh ê-te

Mọi rune, và cả [[LightTether]], được làm từ [[EtherShard|mảnh ê-te]]: bốn [[CrystalShard|mảnh pha lê]] quanh một [[Feather]] làm ra hai mảnh. Mảnh pha lê lấy từ [[Glowcrystal]], trong các hang pha lê.

{{recipe EtherShard}}

## Ba rune

| Rune | Tác dụng | Nghỉ |
|---|---|---|
| [[EtherStepRune]] | Đưa bạn đi 5 khối theo hướng nhìn, trong chớp mắt | 1,2 giây |
| [[RisingColumnRune]] | Dựng một cột sáng dưới chân bạn trong 6 giây | 10 giây |
| [[EtherBridgeRune]] | Lát những tấm ánh sáng dưới chân bạn trên khoảng không trong 5 giây | 8 giây |

### Rune Bước Ê-te

{{recipe EtherStepRune}}

- Bạn bước 5 khối về nơi bạn nhìn, lên và xuống cũng được, và giữ tốc độ đang có: đang rơi mà bước thì rơi tiếp, đang chạy mà bước thì chạy tiếp.
- Nó dừng ngay trước tường, và không bao giờ đi qua cổng. Sát tường thì nó không thi triển và cũng không phải nghỉ.
- Giữ phím thì nó chỉ thi triển một lần: nhấn lại cho bước kế tiếp.
- Bước xuống thì tính vào độ cao cú rơi của bạn; bước lên thì không trừ bớt chút nào.

### Rune Cột Vươn

{{recipe RisingColumnRune}}

- Cột đứng ở nơi bạn thi triển, rộng 2 khối xung quanh và cao 20 khối, trong 6 giây, và mờ dần về phía đỉnh.
- Đi vào trong nó thì được nâng lên khoảng 6 khối mỗi giây. Lén để từ từ hạ xuống. Rơi trong đó không bao giờ đau.
- Lượn vào nó thì nó nâng bạn như một luồng nhiệt và trả lại các lần vỗ cánh.
- Ai cũng dùng được cột của bạn, không riêng gì bạn.

### Rune Cầu Ê-te

{{recipe EtherBridgeRune}}

- Trong 5 giây, bạn đi tới đâu trên khoảng không thì một tấm ánh sáng được lát dưới chân tới đó, ở độ cao nơi bạn thi triển cây cầu: cứ bước ra trên một khe vực, nó đỡ bạn.
- Mỗi tấm tan đi 3 giây sau khi bạn rời nó. Đứng lại trên nó thì nó còn đó.
- Nhảy lên thì vẫn đáp lại trên cầu; tấm sáng không bao giờ được lát vào trong một khối, chỉ trong không khí.
- Các tấm không đào được và không nhặt được, và không bản lưu nào giữ chúng.

## Dây sáng

{{recipe LightTether}}

[[ChainGrapple|Móc xích]] được làm lại bằng ánh sáng. Nó đeo ở ô kích hoạt, ném và dùng cùng một cách, bằng phím phụ kiện (xem [[guide:controls|điều khiển]]), theo cùng các quy tắc, nhưng tia sáng của nó bám được tới **28 khối**, so với 18 của dây xích. Nó kéo nhanh ngang dây xích.

## Nên biết

- Cột và cầu đứng theo hướng trên của thế giới: dưới sức kéo của một [[GravityCrystal|pha lê trọng lực]] chúng không thi triển, và không phải nghỉ. Bước ê-te thì dùng được với mọi hướng kéo.
- Không rune nào thi triển được khi bạn đang bay ở chế độ Sáng tạo.
- Các máy chủ và trò chơi của mạng chính thức có thể tắt các rune: luật *blinking* của */gamerule*, trong [[guide:commands|lệnh]]. Cột hoặc cầu đã thi triển thì vẫn chạy hết thời gian.
