# Claude: bạn bè, cài đặt và chi phí

Ai được nói chuyện với Claude trong thế giới của bạn, nó tự làm những gì, nó nhớ gì, và nó tốn bao nhiêu. Xem [[guide:claude|Claude]] để bắt đầu.

## Bạn bè

Trong thế giới mở cho bạn bè, Claude vẫn là của bạn. Trong ngăn các luồng, bạn cấp cho từng người bạn một quyền:

| Quyền | Claude làm gì cho họ |
|---|---|
| Không quyền | Không gì cả: họ được bảo là hãy hỏi bạn |
| Đọc | Trả lời họ, và nhìn thế giới |
| Đề xuất | Hiện cả hình ảnh nổi, thứ chỉ mình bạn đồng ý được |
| Xây | Xây cả cho họ |

Mỗi người bạn còn có một hạn mức: mặc định 10 tin nhắn mỗi giờ và 1 đô la mỗi ngày. Quyền và hạn mức được giữ cùng thế giới. Bạn bè gõ */claude* và tin nhắn của họ, rồi đọc câu trả lời trong trò chuyện. Dù họ có quyền gì, Claude cũng không bao giờ di chuyển bạn hay chạy lệnh của người điều hành cho họ.

## Nó tự nói những gì

Khi bạn đã nói chuyện với Claude trong một phiên:

- trò chơi báo cho bạn khi đêm sắp xuống hoặc bạn bị thương nặng, nhiều nhất 5 phút một lần;
- Claude có thể cho bạn biết một sinh vật thù địch đang ở gần căn cứ, một quặng hiếm lộ ra ngay cạnh bạn, hoặc một người bạn vừa vào, nhiều nhất 30 phút một lần.

Nó không bao giờ tự hành động vì một lời báo. “Đừng báo mình chuyện trời tối nữa” sẽ dừng một loại.

## Việc định kỳ

Việc định kỳ là điều Claude làm khi đến giờ: “mỗi tối, thắp đuốc quanh căn cứ”. Nó vẫn chạy trong các phiên sau, và tự khởi động Claude nếu cần, tốn một chút. Bảo Claude quên nó đi khi bạn không còn muốn nữa.

## Nó nhớ gì

Claude giữ một trí nhớ cho mỗi thế giới: những nơi bạn đặt tên, sở thích của bạn, công việc đang làm và những gì các tác tử đã xây. Cuộc trò chuyện tiếp tục từ chỗ dừng khi thế giới mở lại, và một tác tử bị dừng giữa chừng có thể làm tiếp.

Trí nhớ đó là một tệp bạn đọc và sửa được: *saves/<world>/claude/memory.md*. Bên cạnh nó, *skills/* giữ các đoạn mã đã chạy tốt, để các tác tử dùng lại.

## Nó tốn bao nhiêu

Claude làm việc qua Claude Code của chính bạn, và dùng tài khoản của nó. Dưới tiêu đề mỗi luồng, ngăn của Claude hiện số token và chi phí ước tính bằng đô la. Để tốn ít hơn:

- nói chính xác bạn muốn gì, và ở đâu: cây gậy giúp được việc này;
- xin đề xuất trước một công trình lớn;
- dừng luồng bạn không cần nữa, từ ngăn của Claude;
- chọn mô hình nhẹ hơn, hoặc tắt thanh tra, trong cài đặt bên dưới.

## Tệp cài đặt

*agent/claude.json*, trong thư mục trò chơi, được đọc mỗi khi một luồng bắt đầu:

| Tên | Mặc định | Đặt điều gì |
|---|---|---|
| *models* | xem trong tệp | Mô hình của Claude, của các tác tử và của thanh tra |
| *inspection* | *true* | Có thanh tra xem các công trình lớn hay không |
| *inspect_from* | *500* | Số khối ít nhất của một công trình được thanh tra |
| *direct_cells* | *256* | Công trình lớn nhất mà Claude tự đặt; 0 thì giao mọi công trình cho tác tử |
| *initiative* | *true* | Nó có được báo cho bạn hay không |
| *watch_minutes* | *30* | Số phút ít nhất giữa hai lời báo của Claude |
| *routines* | *true* | Việc định kỳ có chạy hay không |

Tia sáng trên vai bạn, những người thợ xây nhỏ và các cột sáng chỉ để cho đẹp: **Cài đặt**, **Giao diện**, “Claude trong thế giới” ẩn chúng đi.

## Những gì được gửi đi

Những gì bạn viết cho Claude, và những gì nó thấy trong thế giới để trả lời bạn, được gửi tới Anthropic qua Claude Code, như khi bạn tự dùng Claude Code.

Ngoài ra, **Cài đặt**, **Dữ liệu**, “Báo cáo Claude” có thể gửi cho những người làm ra rustcraft câu chuyện các yêu cầu của bạn, để cải thiện Claude trong trò chơi: bạn đã viết gì, nó đã trả lời và làm gì, và tốn bao nhiêu. Nó tắt cho tới khi bạn bật. Tin nhắn của bạn bè và trò chuyện giữa người chơi không bao giờ được gửi, và các báo cáo bị xóa sau 30 ngày.

## Các chương trình khác

*/agent on* cho một chương trình khác trên máy tính của bạn, như một tác tử AI của riêng bạn, hành động trong thế giới thay bạn trong lúc bạn chơi. */agent off*, hoặc rời thế giới, sẽ tắt nó. Xem [[guide:commands|lệnh]].
