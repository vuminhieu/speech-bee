# Hướng dẫn sử dụng Speech Bee

Mới dùng lần đầu? Hãy xem [cách cài đặt](../README.md#cài-đặt) và [ba bước làm video đầu tiên](../README.md#làm-video-đầu-tiên) trước. Trang này giải thích kỹ từng phần, bạn chỉ cần mở mục mình cần.

**Vietsub và lồng tiếng**

- [Chuẩn bị video](#chuẩn-bị-video): chọn kiểu video, phụ đề, giọng đọc
- [Duyệt bản dịch](#duyệt-bản-dịch): sửa lời, xưng hô, giọng nhân vật, cảm xúc
- [Nhận video](#nhận-video): tệp nằm ở đâu, máy tự kiểm gì
- [Sửa video đã làm](#sửa-video-đã-làm)
- [Phim tiếng Trung](#phim-tiếng-trung)
- [Phim tiếng Nhật](#phim-tiếng-nhật)
- [Phim nhiều tập](#phim-nhiều-tập)
- [Quản lý phim và video](#quản-lý-phim-và-video)

**Các phần khác**

- [Quản lý giọng](#quản-lý-giọng)
- [Text to Speech](#text-to-speech)
- [Speech to Text](#speech-to-text)
- [Cài đặt](#cài-đặt)
- [Dung lượng](#dung-lượng)
- [Cập nhật](#cập-nhật)
- [Di chuyển trong ứng dụng và phím tắt](#di-chuyển-trong-ứng-dụng-và-phím-tắt)

**Khi cần trợ giúp**

- [Lỗi thường gặp](#lỗi-thường-gặp)
- [Những điều Speech Bee chưa làm được](#những-điều-speech-bee-chưa-làm-được)
- [Dữ liệu nằm ở đâu](#dữ-liệu-nằm-ở-đâu)

## Chuẩn bị video

Kéo video vào màn **VietSub và Thuyết Minh**. Ứng dụng nhận MP4, MOV, MKV và WebM, nói tiếng Anh, tiếng Trung hoặc tiếng Nhật.

Hai điều cần chọn là **tiếng gốc** của video và mục **Lấy lời từ đâu** (**Nghe từ video**, **Phụ đề trong video**, **Tệp tiếng gốc** hoặc **Tệp tiếng Việt**). Các mục còn lại đã có lựa chọn sẵn; mục đang đóng vẫn ghi bạn đang chọn gì.

- **Tự điền sẵn cho lần sau:** sau khi bạn bắt đầu một video hoặc thêm vào hàng đợi, ứng dụng nhớ tiếng gốc, nguồn lời và các tùy chọn khác (trừ ô **Dừng để duyệt bản dịch**). Khi thêm tập vào một phim, ứng dụng ưu tiên điền **Theo phim** (tiếng gốc) và **Như tập gần nhất** (nguồn lời); với video lẻ thì điền **Như lần trước**. Thoát ra mà chưa bắt đầu thì lựa chọn không bị ghi đè.
- **Kiểm tra nhãn tiếng trong video:** với video lẻ, nếu nhãn luồng tiếng của video khác tiếng gốc lần trước (hoặc các video trong cùng lô có nhãn tiếng khác nhau), ứng dụng sẽ để trống ô tiếng gốc và hiện cảnh báo để bạn chọn lại.

![Kéo video vào, chọn tiếng gốc rồi bắt đầu](images/long-tieng-bat-dau.gif)

### Chọn kiểu video

| Kiểu | Bạn nhận được |
|---|---|
| **Cả hai** | Giọng Việt trên lời gốc nhỏ, kèm phụ đề |
| **Vietsub** | Tiếng gốc giữ nguyên, thêm phụ đề Việt |
| **Lồng tiếng** | Giọng Việt trên lời gốc nhỏ, không có phụ đề |

Đổi kiểu sau khi làm xong cũng được. Máy chỉ làm phần còn thiếu, không chép lời hay dịch lại.

Với hai kiểu có giọng Việt, bạn chọn lời gốc nhỏ tới mức nào (có ba mức) hoặc bỏ hẳn. Nhạc và tiếng động luôn được giữ. Tệp chỉ có một luồng tiếng là bản tiếng Việt, vì Windows Media Player hay phát nhầm tiếng gốc khi có hai luồng.

### Chọn cách hiện phụ đề

| | **In vào hình** (mặc định) | **Lớp rời** |
|---|---|---|
| Khi xem | Luôn hiện, kể cả khi đăng lên mạng | Bật tắt được, có thể không hiện khi đăng lên mạng |
| Hình | Phải nén lại | Giữ nguyên như bản gốc |
| Tệp nhận được | Một video | Video và một tệp `.srt` |
| Video HDR | Đổi về màu thường | Giữ nguyên HDR |

Khi in vào hình, bạn chọn được cỡ, màu, viền hoặc nền, và độ cao của chữ. Khung hình bên trái cho xem trước ngay.

### Che phụ đề gốc in sẵn trên hình

1. Chọn **In vào hình**.
2. Bấm **Tìm chỗ phụ đề** để máy tự đặt vùng che, hoặc kéo chuột trên hình để tự khoanh.
3. Chọn làm mờ hoặc phủ đen. Phụ đề Việt sẽ nằm đúng chỗ đó.

Bình thường vùng che chỉ hiện khi phụ đề gốc hiện ra. Muốn che từ đầu tới cuối thì chọn **Suốt video**. Hình xem trước luôn vẽ vùng che, kể cả ở khung không có phụ đề gốc.

### Dùng phụ đề có sẵn thay vì để máy nghe

Có sẵn phụ đề thì máy không phải nghe, nên không nghe nhầm. Ở mục **Lấy lời từ đâu**, bạn chọn một trong bốn cách:

- **Nghe từ video:** máy tự nghe tiếng gốc trong video rồi dịch sang tiếng Việt.
- **Phụ đề trong video:** máy lấy phụ đề đi kèm tệp hoặc đọc chữ in trong hình, rồi dịch. Không tìm thấy thì máy tự nghe và báo cho bạn khi duyệt. Video tiếng Anh cần tải thêm 31 MB cho việc này.
- **Tệp tiếng gốc:** lấy lời từ tệp `.srt` hoặc `.vtt` tiếng gốc để máy chỉ dịch.
- **Tệp tiếng Việt:** lấy lời từ tệp `.srt` hoặc `.vtt` tiếng Việt để máy chỉ đọc và ghi video, không dịch lại.

Bạn cũng có thể thả thẳng tệp `.srt` hoặc `.vtt` (tối đa 20 MB) vào cửa sổ — ứng dụng tự nhận ra tệp là tiếng Việt hay tiếng gốc và chọn đúng mục. **Tệp phụ đề cùng tên nằm cạnh video** được tự tìm ra, kể cả khi thêm nhiều tập.

Ghi chú như `[tiếng nhạc]` và tên người nói viết hoa như `ANNA:` được bỏ đi. Lời Việt trong tệp của bạn không bị rút ngắn.

### Ghi tên riêng trước khi dịch

Ở mục **Bản dịch**, ghi tên nhân vật và từ chuyên môn kèm cách viết tiếng Việt để máy dịch thống nhất. Lưu thành bộ tên để dùng lại cho video khác, ngoài phim đang làm.

## Duyệt bản dịch

Dịch xong, máy dừng lại chờ bạn. Dải vàng ở đầu trang dẫn thẳng tới bản dịch đang chờ. Trong lúc bạn duyệt, máy đọc sẵn giọng Việt; duyệt xong nó chỉ đọc lại những câu bạn vừa sửa.

Không cần duyệt thì bỏ chọn **Dừng để duyệt bản dịch** trước khi bắt đầu, máy sẽ làm một mạch tới khi có video.

![Sửa một câu dịch rồi bấm Duyệt và tạo video](images/long-tieng-duyet.gif)

### Sửa lời

- Bấm vào câu tiếng Việt để sửa. **Enter** lưu và sang câu sau, **Esc** bỏ chữ vừa gõ.
- **Tự lưu khi đóng hoặc cập nhật ứng dụng:** nếu bạn đang gõ dở trong một ô câu mà đóng cửa sổ hoặc bấm khởi động lại để cập nhật, ứng dụng sẽ tự lưu trước. Nếu lưu lỗi, hộp thoại sẽ hiện ra để bạn chọn **Thử lại**, **Ở lại** hoặc **Vẫn đóng** / **Vẫn cập nhật**. *(Riêng trường hợp tắt Windows hoặc mất điện đột ngột không bảo đảm lưu kịp.)*
- Máy nghe sai câu gốc thì sửa câu gốc, rồi cho dịch lại một lượt những câu đó.
- Câu đang chọn hiện cỡ lớn dưới video, để xem lại đoạn đó, nghe thử và đổi giọng tại chỗ.
- **Xem trước phụ đề trên video:** khi chọn **In vào hình**, khung video hiện phụ đề đúng cỡ, màu, viền/nền, độ cao và vùng che như bản xuất. Nếu có vùng che, nút **Ẩn vùng che** / **Hiện vùng che** giúp tạm ẩn vùng che để soi hình gốc mà không đổi video xuất (nút này tạm khóa kèm chú thích *Đang nghe tiếng gốc* khi bạn chuyển sang nghe tiếng gốc ở chế độ **Cả hai**). Với **Lớp rời**, **Lồng tiếng** đang chờ duyệt hoặc vùng che **Khi có chữ**, dưới thanh điều khiển có dòng ghi chú phần nào chỉ là gần đúng hoặc chỉ hiện để duyệt.
- Dưới khung video có thanh tua từng 0,1 giây, nút chỉnh âm lượng (có tắt tiếng và được nhớ cho lần mở sau) và tốc độ xem (`1×`, `1,25×`, `1,5×` — chỉ dùng để xem, không đổi tốc độ video xuất).
- Bấm **⋯** ở mỗi câu để sửa mốc giờ, tách làm hai, gộp với câu sau, hoặc chọn giọng riêng.
- Câu không cần, ví dụ chữ quảng cáo bị đọc nhầm thành lời, thì bấm thùng rác để xóa. Logo và tên kênh TikTok thì máy tự bỏ. Muốn xóa nhiều câu một lượt, bấm **Chọn câu**, đánh dấu rồi bấm **Xóa**. Câu đã xóa không được đọc và không có phụ đề; lấy lại bằng **Hoàn tác** hoặc ở mục **Đã xóa**.
- Có thể tìm và thay hàng loạt, giữ tiếng gốc ở câu tùy chọn, hoặc dịch lại theo tên riêng và ghi chú.

Không có thời gian xem hết? Lọc **Cần xem** để chỉ thấy những câu máy nghi ngờ, ví dụ câu còn từ vô nghĩa. Câu có thể quá dài và câu đã rút gọn cho kịp hình cũng lọc riêng được.

### Sửa xưng hô và chọn giọng cho nhân vật

Máy chưa biết ai đang nói, nên bạn cần chỉ cho nó:

1. Bấm **Chọn câu**, đánh dấu các câu của một nhân vật. Giữ **Shift** để chọn cả đoạn.
2. Chọn giọng cho những câu đó, hoặc bấm **Đổi xưng hô** để đổi một lượt, ví dụ "ông" thành "chú".

Trước khi đổi xưng hô, bạn xem trước được từng chỗ. Đổi xong vẫn có **Hoàn tác**.

### Thêm cảm xúc

Chọn **Vui**, **Buồn** hoặc **Giận** cho câu cần nhấn, ngay cạnh chỗ chọn giọng. Câu không chọn thì đọc bình thường. Cùng một cảm xúc, hợp giọng này có thể không hợp giọng khác, nên bấm **Nghe câu này** trước.

## Nhận video

![Màn báo đã lồng tiếng xong](images/long-tieng-xong.png)

Video mới nằm ngay cạnh video gốc và không ghi đè tệp có sẵn. Tên tệp cho biết kiểu video:

- `… (tiếng Việt).mp4` là **Cả hai**
- `… (vietsub).mp4` là **Vietsub**
- `… (lồng tiếng).mp4` là **Lồng tiếng**

Tập của một phim thì nằm trong thư mục con mang tên phim.

**Máy tự kiểm video.** Ghi xong, ứng dụng so tệp mới với video gốc và tiếng đã trộn. Chỗ khác lạ được ghi mốc giờ để bạn xem lại. Máy có thể báo nhầm: xem thấy ổn thì bấm **Đã xem, video ổn**.

Bạn có thể sang màn khác hoặc thu nhỏ ứng dụng mà vẫn thấy tiến độ. Dừng hoặc tắt ứng dụng cũng được, lần sau làm tiếp từ chỗ dở.

## Sửa video đã làm

Mọi lựa chọn lúc đầu đều đổi lại được trong **Tùy chọn**, rồi bấm **Xuất video** để lưu bản mới hoặc ghi đè bản cũ. Khi có thay đổi chưa xuất, nút **Xuất video** có chấm báo.

| Bạn đổi | Máy làm lại | Lời bạn đã sửa |
|---|---|---|
| Kiểu phụ đề | Chỉ ghi video | Giữ nguyên |
| Giọng đọc | Đọc lại rồi ghi video | Giữ nguyên |
| Một vài câu | Chỉ đọc lại những câu đó | Giữ nguyên |
| Tên riêng, ghi chú ở mục **Bản dịch** | Dịch lại | Câu bạn tự sửa được giữ |
| Tiếng gốc, nguồn lời ở mục **Nguồn lời** | Làm lại từ đầu | **Mất hết**, ứng dụng hỏi trước |

Khi bấm **Xuất video**, bạn chọn kiểu video, phụ đề, rồi chọn **Lưu thành tệp mới** (mặc định, đặt sẵn tên không trùng và có **Đổi chỗ lưu…** ngay trong hộp thoại; đường dẫn tối đa 240 ký tự) hoặc **Ghi đè bản cũ** (chỉ mở khi bản cũ đúng loại, chưa bị sửa bên ngoài, không đang mở ở chương trình khác và không phải video gốc của dự án nào). Nút **Xem video** chỉ mở tệp MP4, MOV và MKV. Dịch lại từ **Tùy chọn** luôn lưu thành tệp mới, không ghi đè bản cũ. Bấm **Chỉ lưu** để giữ lựa chọn mà chưa chạy lại.

## Phim tiếng Trung

Làm như phim tiếng Anh, chỉ chọn **Tiếng Trung** ở bước đầu. Lần đầu, ứng dụng mời tải thêm khoảng 1 GB.

![Chọn Tiếng Trung làm tiếng gốc của video](images/long-tieng-tieng-trung.png)

- **Ghi tên trước bằng chữ Hán,** kèm tên Việt. Máy nghe và dịch đều đúng hơn. Quên ghi thì mở **Tùy chọn**, mục **Nguồn lời**, chọn **Nghe lại**; việc này làm mất lời đã sửa.
- **Phim có phụ đề Trung in sẵn:** dù bạn để máy nghe, nó vẫn đọc phụ đề đó để sửa chữ nghe nhầm. Câu đã sửa có dòng **Máy nghe** và nút **Dùng lời nghe** nếu bạn muốn lấy lại lời cũ.
- **Thêm cách xưng hô** ghi sẵn câu dặn cho máy dịch, ví dụ người bán gọi khách là "ngài". Chỉ nên dặn một cách hay gặp nhất, vì máy dễ dùng lẫn cho người khác. Phần còn lại đổi khi duyệt.

## Phim tiếng Nhật

Làm như phim tiếng Anh, chỉ chọn **Tiếng Nhật** ở bước đầu. Lần đầu, ứng dụng mời tải thêm 650 MB.

- **Ghi tên nhân vật bằng chữ Nhật,** kèm cách viết bạn muốn, ví dụ `Haibara` và `灰原`. Không ghi thì một tên có thể bị dịch thành nhiều kiểu. Đã dịch rồi mới ghi thì mở **Tùy chọn** và chọn dịch lại, không cần nghe lại.
- **Senpai, -kun, -chan:** máy dịch 先輩 thành "anh, chị khóa trên" và bỏ các đuôi -san, -kun, -chan. Muốn giữ chữ senpai thì ghi `senpai` và `先輩` vào bảng tên.
- **Bài hát** hay ra lời vụn vô nghĩa. Khi duyệt, bấm **Chọn câu**, giữ `Shift` để đánh dấu cả đoạn rồi bấm **Xóa**.
- **Tiếng ho, tiếng kêu** được giữ nguyên tiếng gốc, không có phụ đề.
- **Xưng hô** phải xem kỹ. Tiếng Nhật hay bỏ chủ ngữ, nên máy đoán sai nhiều hơn phim tiếng Anh.

## Phim nhiều tập

1. **Thêm các tập.** Chọn nhiều tệp, bấm **Chọn thư mục**, hoặc kéo cả thư mục vào. Tệp loại khác và thư mục con bị bỏ qua, ứng dụng sẽ báo tên.
2. **Đặt tên phim và xem lại số tập.** Ứng dụng đọc số từ tên tệp. Ô vàng là tập chưa rõ hoặc trùng số, cần bạn điền. Tệp gộp hai tập thì ghi `7-8`, tập phụ thì ghi `7.5`.
3. **Chọn tiếng gốc, giọng, tên riêng** dùng chung, rồi thêm vào hàng đợi.
4. **Để máy chạy.** Nó chép lời và dịch hết các tập, có thể để qua đêm. Máy tính không tự ngủ trong lúc này.
5. **Duyệt từng tập.** Ở trang của phim, bấm **Duyệt từ tập …**. Duyệt xong một tập, tập kế tiếp tự mở, còn máy ghi video của tập vừa duyệt.

Có tập mới? Mở phim rồi bấm **Thêm tập**, hoặc thả lại cả thư mục. Tập đã có tự được bỏ ra, tùy chọn thì lấy theo phim.

**Mẹo để cả phim dịch thống nhất**

- Phim chưa có bộ tên thì bật **Chờ duyệt tập đầu rồi mới dịch các tập sau**.
- Duyệt một tập có tên riêng mới, ứng dụng hỏi có dùng cho các tập còn lại không. Tập đã dịch được dịch lại, câu bạn đã sửa giữ nguyên.

**Hàng đợi**

- Đổi thứ tự, tạm dừng và chạy tiếp lúc nào cũng được.
- Tập bị lỗi được bỏ qua kèm lý do, có nút **Thử lại**.
- Mở lại ứng dụng thì hàng đứng yên tới khi bạn bấm **Chạy tiếp**.

**Video không cùng một phim** thì chọn **Các video riêng** và đặt tên từng cái. Phim có nhiều phần thì mỗi phần là một phim riêng.

## Quản lý phim và video

- Tìm theo tên, hoặc lọc theo **Phim**, **Video lẻ**, **Chờ duyệt**, **Đang dở**, **Đã xong**.
- Bấm bút chì để đổi tên. Tệp ghi từ lúc đó dùng tên mới, tệp đã có giữ nguyên.
- **Dọn tệp nặng** lấy lại khoảng 75 đến 80% dung lượng của bản đã xuất mà vẫn sửa và xuất lại được.
- Xóa một bản lồng tiếng thì có ô chọn chuyển cả video đã xuất vào Thùng rác.
- **Bỏ nhóm phim** đưa các tập về thành video riêng. **Xóa phim** xóa mọi tập.

Video gốc của bạn không bao giờ bị xóa.

## Quản lý giọng

![Danh sách giọng có sẵn với nút nghe thử](images/quan-ly-giong.png)

Có 33 giọng Việt dùng ngay. Tìm theo tên, lọc theo miền, nam nữ, phong cách, và bấm nút phát để nghe thử.

- **Yêu thích** đưa giọng lên đầu ở những nơi chọn giọng. **Ẩn** cất giọng có sẵn mà bạn không dùng, hiện lại lúc nào cũng được.
- Đổi tên được mọi giọng. Chỉ giọng bạn tạo mới xóa được.

### Tạo giọng của riêng bạn

1. Bấm **Tạo giọng**, rồi kéo tệp ghi âm vào (WAV, MP3, M4A, MP4, AAC, FLAC, OGG).
2. Kéo vùng màu xanh tới đoạn nói rõ nhất, dài 3 đến 8 giây.
3. Đặt tên, xác nhận người có giọng đã đồng ý, rồi bấm **Tạo giọng**.

![Chọn đoạn mẫu trên sóng âm để tạo giọng](images/tao-giong.png)

> Chỉ tạo giọng khi người có giọng nói đó đã đồng ý.

Ứng dụng giữ thêm một bản của mỗi giọng bạn tạo. Tệp giọng bị hỏng hoặc bạn cài lại ở thư mục khác thì giọng tự trở lại ở lần mở sau.

## Text to Speech

![Gõ văn bản, chọn giọng Mai Anh rồi bấm Đọc](images/doc-van-ban.gif)

Gõ, dán hoặc kéo tệp `.docx`, `.doc`, `.txt` vào, chọn giọng, rồi bấm **Đọc** hoặc `Ctrl+Enter`. Bấm **Lưu** để lấy tệp WAV.

- Đọc cả bài, phần bôi đen, hoặc từ con trỏ. Mỗi lần tối đa 200.000 ký tự, tốc độ từ 0,5× đến 2×.
- Phông cũ `.VnTime` (TCVN3) được tự đổi sang Unicode. Phông VNI chỉ được cảnh báo.
- Bản nháp và mọi bản đọc được tự lưu.

## Speech to Text

![Bản chép lời chia theo mốc thời gian](images/chep-loi.png)

Kéo tệp ghi âm vào, ứng dụng chép ngay và chia theo mốc thời gian. Bấm vào câu sai để sửa, rồi **Sao chép** hoặc **Lưu tệp TXT**.

- Nhận WAV, MP3, M4A, MP4, AAC, FLAC, OGG.
- **VietNote** chính xác hơn, nhất là khi lẫn tiếng Anh. **viet-asr** nhẹ hơn.
- Dấu câu, chữ hoa và chữ số được thêm sẵn khi dùng VietNote, ví dụ "hai không hai lăm" thành "2025".
- Mọi bản chép được tự lưu. Xóa bản chép không đụng tới tệp gốc.

## Cài đặt

**Giao diện.** Chọn nền sáng, tối hoặc theo máy; cỡ chữ nhỏ, vừa, lớn; và mức chuyển động. Dùng Remote Desktop thì chọn chuyển động **Mượt**, vì Windows thường tắt hiệu ứng khi đó.

![Chọn nền sáng, tối và cỡ chữ](images/giao-dien.png)

**Cách đọc.** Dạy máy đọc tên riêng và từ viết tắt theo ý bạn, ví dụ `OpenAI` đọc là `Open Ây Ai`. Bấm **Thêm từ**, nghe so sánh hai cách rồi lưu.

![Bảng dạy máy cách đọc tên riêng và từ viết tắt](images/cach-doc.png)

- Dùng chung cho Text to Speech lẫn video lồng tiếng. Văn bản và phụ đề vẫn giữ chữ gốc.
- Có phân biệt chữ hoa và chữ thường: dòng `AI` không đụng tới chữ "ai".
- Video đã lồng tiếng có nút đọc lại riêng những câu có từ vừa đổi.

## Dung lượng

![Danh sách những gì ứng dụng đã lưu và dung lượng của chúng](images/dung-luong.png)

Xem bản đọc, bản chép lời và bản lồng tiếng đang chiếm bao nhiêu chỗ, rồi đánh dấu những mục muốn xóa hoặc dọn.

- Ứng dụng không tự xóa gì. Mục bạn xóa ở đây thì không lấy lại được.
- Video gốc, video đã xuất và tệp ghi âm gốc vẫn còn. Muốn xóa cả video đã xuất thì xóa trong màn **VietSub và Thuyết Minh**.

## Cập nhật

Có bản mới thì một khung nhỏ hiện ở góc dưới bên trái. Bấm **Cập nhật** để tải, rồi **Khởi động lại để cập nhật**. Bấm **Đóng** thì lần mở sau ứng dụng nhắc lại.

![Khung báo bản mới ở góc dưới, cạnh nút trên thanh bên](images/cap-nhat.png)

- Ứng dụng chỉ tải và cài khi bạn đồng ý, và chỉ tải phần thay đổi. Giọng và dữ liệu của bạn được giữ nguyên.
- Muốn xem ngay có bản mới không, bấm **Kiểm tra cập nhật** ở thanh bên. Việc tự kiểm tra tắt được trong **Cài đặt**, phần **Cập nhật**.
- Cài đè bằng bộ cài đầy đủ không còn hỏi gỡ bản cũ, giữ nguyên công cụ và mô hình đã tải, và dùng lại thư mục cài cũ. Nếu cần lùi về bản cũ bằng bộ cài của bản trước, hãy chọn **Không gỡ cài đặt**.

## Di chuyển trong ứng dụng và phím tắt

| Phím | Việc |
|---|---|
| `Ctrl+1` đến `Ctrl+6` | Chuyển màn: VietSub và Thuyết Minh, Text to Speech, Speech to Text, Quản lý giọng, Dung lượng, Cài đặt |
| `Ctrl+B` | Thu gọn hoặc mở rộng thanh bên |
| `Ctrl+Enter` | Đọc văn bản trong Text to Speech |
| `Space` | Phát hoặc dừng video khi duyệt bản dịch (ngoài ô nhập chữ) |
| `Ctrl+Space` hoặc `F8` | Phát hoặc dừng video ngay cả khi đang gõ trong ô câu |
| `←` / `→` | Lùi hoặc tiến 1 giây khi duyệt bản dịch (ngoài ô nhập chữ) |
| `Shift+←` / `Shift+→` | Lùi hoặc tiến 0,1 giây khi duyệt bản dịch (ngoài ô nhập chữ) |

- Chuyển sang màn khác rồi quay lại thì vẫn ở chỗ đang làm dở. Bấm lại mục đang mở ở thanh bên để về trang đầu của màn đó.
- Kéo vạch giữa hai khung để đổi bề rộng, bấm đúp để về mặc định.

## Lỗi thường gặp

| Hiện tượng | Cách xử lý |
|---|---|
| Windows cảnh báo khi mở bộ cài | Bộ cài chưa ký số nên SmartScreen có thể cảnh báo. Chỉ chạy tệp tải từ [trang phát hành](https://github.com/vuminhieu/speech-bee/releases) |
| Bộ cài báo lỗi khi mở tập tin để ghi | Chờ vài giây rồi bấm **Thử lại**, đừng bấm **Bỏ qua** |
| Báo "Máy này không in được phụ đề vào hình" | Cập nhật trình điều khiển của card đồ họa (card NVIDIA cần từ bản 610 trở lên để in phụ đề bằng card; GTX 900 và GTX 10 sẽ nén bằng CPU nên chậm hơn), hoặc chọn phụ đề là **Lớp rời** |
| Bước dịch hoặc tách lời bỗng chậm hẳn | Card đồ họa có thể vừa lỗi và máy chuyển sang chạy bằng CPU. Cập nhật trình điều khiển của card, tắt phần mềm quay màn hình và lớp phủ trò chơi |
| Báo cần ít nhất 14 GB RAM trống để chạy bằng CPU | Card đồ họa không chạy được bộ dịch. Đóng bớt ứng dụng rồi thử lại, và cập nhật trình điều khiển của card |
| Đang tải phần lồng tiếng thì mất mạng | Mở lại màn **VietSub và Thuyết Minh**, bấm **Tải tiếp** |
| Phụ đề gốc vẫn lộ ra một vài chỗ | Chữ quá mờ có thể bị sót. Chọn che **Suốt video** trong **Tùy chọn** rồi bấm **Xuất video** |
| Xưng hô sai | Dùng **Đổi xưng hô** khi [duyệt bản dịch](#sửa-xưng-hô-và-chọn-giọng-cho-nhân-vật) |
| Tên riêng đọc sai | Thêm từ ở **Cài đặt**, phần **Cách đọc** |
| Lỡ chọn nhầm tiếng gốc | Mở **Tùy chọn**, mục **Nguồn lời** để đổi. Lời đã sửa sẽ mất |

## Những điều Speech Bee chưa làm được

**Nghe và dịch**

- Không biết ai đang nói, nên xưng hô có thể sai và bạn phải tự chọn giọng cho từng nhân vật.
- Tiếng Trung chỉ có tiếng phổ thông, và hay nhầm từ đồng âm, nhất là thuật ngữ.
- Phim tiếng Trung có phụ đề khác hẳn lời nói thì được dịch theo phụ đề.
- Tiếng Nhật mới được thử trên một tập anime và hai phim cũ. Lời trong bài hát hầu như không dùng được.
- Chữ in trong hình như biển hiệu không được dịch.

**Đọc phụ đề có sẵn trên hình**

- Chỉ đọc được chữ nằm ngang ở phần dưới hình. Phụ đề Nhật viết dọc không đọc được.
- Khi dùng phụ đề thay lời nghe, lời nói không có phụ đề sẽ không được dịch, còn chữ chú thích nằm cùng chỗ thì bị dịch như lời nói.
- Với video tiếng Anh, đọc phụ đề in trong hình lâu hơn nghe.

**Che phụ đề gốc**

- Máy chỉ tìm phụ đề cùng tiếng gốc. Phim nói tiếng Anh mà in chữ Trung, hoặc phim không tìm thấy phụ đề, thì vùng che có mặt suốt video.
- Video chưa được đọc phụ đề thì ghi lâu hơn, vì máy phải đọc hình trước. Video tiếng Anh, tiếng Nhật cần tải thêm mô hình đọc phụ đề.

**Tệp video**

- Phụ đề có sẵn trong tệp MP4, MOV không được giữ khi chọn **Lồng tiếng** hoặc in phụ đề vào hình, vì trình phát sẽ tự bật nó.
- WebM không ghi thời lượng, thường do trình duyệt quay, không dùng được.
- Tự kiểm video chỉ tìm chỗ hỏng khi ghi, không biết bản dịch hay giọng đọc có đúng không. Nó có thể bỏ sót chỗ hỏng rất ngắn: tiếng mất khoảng một giây, hình hỏng dưới nửa phút ở phim dài.
- Bản lồng tiếng làm từ trước khi có tính năng xóa video chưa có ô xóa video, tới lần xuất kế tiếp.

**Văn bản và ghi âm**

- Tệp Word: không đọc số thứ tự tự động, đầu trang, chân trang và chú thích. Không mở được tệp có mật khẩu hoặc từ Word 95 trở về trước. Chữ đã xóa khi theo dõi thay đổi có thể còn sót trong tệp `.doc`.
- Chưa hủy được khi đang tạo giọng hoặc chép lời.
- Chép lời cần khoảng 700 MB RAM cho mỗi giờ ghi âm ở 48 kHz.
- Dấu câu do VietNote thêm đôi khi sai, nhất là dấu phẩy.

Mỗi lúc chỉ mở được một cửa sổ Speech Bee.

## Dữ liệu nằm ở đâu

Bấm **Mở thư mục dữ liệu** ở màn **Dung lượng**, hoặc mở `%LOCALAPPDATA%\vn.speechbee.desktop\`.

| Dữ liệu | Nơi lưu |
|---|---|
| Bản lồng tiếng đang làm và đã làm | `dubbing\`, khoảng 4 GB cho phim 100 phút |
| Âm thanh các bản đọc | `readings\` |
| Bản chép lời, phim, bộ tên, cách đọc, cài đặt, bản giữ thêm của giọng bạn tạo | `speech-bee.db` |
| Nhật ký lỗi, có thể chứa đường dẫn tệp | `logs\app.log` |

Video đã xuất không nằm ở đây mà nằm cạnh video gốc.

> **Khi gỡ ứng dụng,** đừng chọn ô xóa dữ liệu nếu còn cần chúng. Ô đó xóa cả thư mục này, gồm bản đọc, bản chép lời, bản lồng tiếng, bộ tên và bản giữ thêm của giọng bạn tạo.
