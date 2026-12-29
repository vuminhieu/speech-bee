# Speech Bee

**Biến phim và video tiếng Anh, tiếng Trung thành bản tiếng Việt, có vietsub, có lồng tiếng, ngay trên máy tính của bạn.**

Kéo video vào, máy chép lời, dịch, rồi dừng lại để bạn duyệt từng câu. Bấm một nút là có video mới: phụ đề Việt trên hình, giọng Việt đọc theo lời thoại, nhạc nền và tiếng động vẫn còn nguyên. Video không rời khỏi máy của bạn.

**[Tải bản mới nhất](https://github.com/vuminhieu/speech-bee/releases/latest)** cho Windows 10/11 x64. Vietsub và lồng tiếng cần card NVIDIA 12 GB, xem [yêu cầu máy](#cài-phần-vietsub-và-lồng-tiếng).

[![Video hướng dẫn nhanh, 26 giây](docs/images/huong-dan-nhanh.gif)](https://github.com/vuminhieu/speech-bee/raw/main/docs/huong-dan-nhanh.mp4)

Bấm vào hình để tải bản có tiếng (1 MB). Lời thuyết minh do chính Speech Bee đọc.

## Ba kiểu video để chọn

| Kiểu | Bạn nhận được | Hợp khi |
|---|---|---|
| **Vietsub** | Tiếng gốc giữ nguyên, thêm phụ đề Việt | Muốn nghe giọng diễn viên thật. Xong nhanh nhất, chỉ mất khoảng một phần ba thời gian |
| **Lồng tiếng** | Giọng Việt trên lời gốc nhỏ, không có phụ đề | Muốn nghe mà không phải đọc chữ |
| **Cả hai** | Giọng Việt trên lời gốc nhỏ, kèm phụ đề Việt | Muốn vừa nghe vừa đọc |

Chọn lúc bắt đầu, đổi lại được khi xuất. Máy chỉ làm phần còn thiếu, không chép lời hay dịch lại.

## Điểm nổi bật

- **Bạn duyệt trước khi ra video.** Sửa câu dịch, đổi xưng hô cho cả nhân vật, dạy máy tên riêng. Câu bạn đã sửa được giữ khi dịch lại.
- **Che phụ đề gốc in sẵn trên hình.** Máy tự tìm chỗ phụ đề cũ, làm mờ hoặc phủ đen, rồi đặt phụ đề Việt vào đó.
- **Làm cả phim bộ.** Thả cả thư mục vào, máy chép lời và dịch lần lượt từng tập, để chạy qua đêm được. Tên riêng và giọng đọc dùng chung cho cả phim.
- **Tận dụng phụ đề có sẵn.** Lấy lời từ tệp `.srt`, `.vtt`, từ phụ đề đi kèm video hoặc in trong hình.
- **33 giọng Việt, thêm giọng của riêng bạn.** Bạn chọn giọng cho từng nhân vật, và cho từng câu đọc **Vui**, **Buồn** hoặc **Giận**.
- **Tự kiểm video.** Ghi xong, máy so với bản gốc và chỉ ra mốc giờ có chỗ khác lạ.

Ngoài ra, Speech Bee còn [đọc văn bản thành tiếng](#text-to-speech) và [chép lời từ tệp ghi âm](#speech-to-text).

## Mục lục

**Dành cho người dùng**

- [Cài đặt để sử dụng](#cài-đặt-để-sử-dụng)
- [VietSub và Thuyết Minh](#vietsub-và-thuyết-minh)
- [Quản lý giọng](#quản-lý-giọng)
- [Các màn khác](#các-màn-khác): Text to Speech, Speech to Text, Dung lượng, Cài đặt
- [Giới hạn](#giới-hạn)
- [Lỗi thường gặp](#lỗi-thường-gặp)

**Dành cho người phát triển**

- [Bắt đầu phát triển](#bắt-đầu-phát-triển)
- [Các lệnh](#các-lệnh)
- [Kiến trúc](#kiến-trúc)
- [Cấu trúc thư mục](#cấu-trúc-thư-mục)
- [Cấu hình và dữ liệu](#cấu-hình-và-dữ-liệu)
- [Kiểm thử](#kiểm-thử)
- [Đóng gói và ra bản mới](#đóng-gói-và-ra-bản-mới)
- [Giấy phép và nguồn](#giấy-phép-và-nguồn)

## Cài đặt để sử dụng

1. Lấy tệp `SpeechBee-<phiên bản>-setup.exe`, khoảng 700 MB, từ [trang phát hành](https://github.com/vuminhieu/speech-bee/releases) hoặc người phụ trách dự án. Bạn cũng có thể [tự đóng gói](#đóng-gói-và-ra-bản-mới).
2. Chạy bộ cài. Không cần quyền quản trị.
3. Mở **Speech Bee**. Đọc văn bản và chép lời dùng được ngay.
4. Muốn làm vietsub và lồng tiếng thì [cài thêm một phần nữa](#cài-phần-vietsub-và-lồng-tiếng), chỉ làm một lần.

Sau khi cài, ứng dụng chiếm khoảng 940 MB. Bộ cài chưa ký số nên Windows SmartScreen có thể cảnh báo. Máy thiếu WebView2 cần có mạng khi cài.

Mọi xử lý diễn ra ngay trên máy. Ứng dụng chỉ dùng mạng để kiểm tra, tải bản cập nhật và tải phần lồng tiếng.

### Cài phần vietsub và lồng tiếng

Chỉ làm một lần. Bộ cài không kèm phần này vì quá lớn.

1. Máy cần card NVIDIA 12 GB, 32 GB RAM và khoảng 18 GB trống ở ổ đang cài Speech Bee.
2. Mở màn **VietSub và Thuyết Minh**, bấm **Tải và cài**. Ứng dụng tải khoảng 14 GB, tự kiểm tra và cài.
3. Để ứng dụng mở tới khi xong. Tạm dừng, mất mạng hoặc tắt máy thì lần sau bấm **Tải tiếp**.
4. Lần đầu chọn **Tiếng Trung**, ứng dụng mời tải thêm khoảng 1 GB. Chỉ làm video tiếng Anh thì không cần.

## VietSub và Thuyết Minh

### Ba bước để có video tiếng Việt

**Bước 1. Đưa video vào và chọn tiếng gốc.** Kéo video vào cửa sổ, chọn **Tiếng Anh** hoặc **Tiếng Trung**, trả lời video có sẵn phụ đề tiếng đó không, đổi tên ở đầu trang nếu muốn, xem lại các mục bên phải nếu cần, rồi bấm **Bắt đầu lồng tiếng**. Mỗi mục đóng lại vẫn ghi bạn đang chọn gì, và phụ đề in vào hình hiện ngay trên khung hình bên trái.

![Kéo video vào, chọn tiếng gốc rồi bắt đầu](docs/images/long-tieng-bat-dau.gif)

**Bước 2. Duyệt bản dịch.** Dịch xong, ứng dụng dừng lại chờ bạn. Bấm vào câu tiếng Việt để sửa, rồi bấm **Duyệt và tạo video**.

![Sửa một câu dịch rồi bấm Duyệt và tạo video](docs/images/long-tieng-duyet.gif)

**Bước 3. Xem kết quả.** Video mới nằm ngay cạnh video gốc.

![Màn báo đã lồng tiếng xong](docs/images/long-tieng-xong.png)

### Phim tiếng Trung

Làm giống hệt phim tiếng Anh, chỉ khác ở chỗ chọn **Tiếng Trung**. Nên ghi trước tên nhân vật bằng chữ Hán để máy nghe và dịch đúng hơn. Phim có phụ đề Trung in sẵn thì ứng dụng tự đọc phụ đề đó để sửa những chữ nghe nhầm; khi duyệt, câu đã sửa có dòng **Máy nghe** và nút **Dùng lời nghe**.

![Chọn Tiếng Trung làm tiếng gốc của video](docs/images/long-tieng-tieng-trung.png)

### Phim bộ

Chọn nhiều tập một lúc, bấm **Chọn thư mục**, hoặc kéo cả thư mục vào. Tệp loại khác như `.avi` và thư mục con bị bỏ qua, ứng dụng sẽ báo tên. Các tập vào **Hàng đợi** và được làm lần lượt:

1. Ghi **Tên phim** và xem lại số tập. Ứng dụng đọc số từ tên tệp; ô vàng là tập chưa rõ hoặc trùng số, cần bạn điền. Cột **Tệp mới** cho thấy trước tên sẽ ghi ra. Chọn tiếng gốc, giọng, tên riêng dùng chung, rồi bấm **Thêm … tập vào hàng đợi**.
2. Máy chép lời và dịch hết các tập, để chạy qua đêm được. Máy tính không tự ngủ khi đang làm.
3. Ở trang của phim, bấm **Duyệt từ tập …** để xem và sửa, kể cả khi tập khác đang chạy. Duyệt xong một tập thì tập chờ duyệt kế tiếp tự mở.
4. Duyệt xong, hàng đợi tự đọc và ghi video của tập đó trước, rồi làm tiếp các tập còn lại. Video mới nằm trong thư mục con mang tên phim, cạnh các tập gốc.

Có tập mới thì mở phim, bấm **Thêm tập**, hoặc thả lại thư mục: các tập đã có tự được bỏ ra, còn tùy chọn thì lấy theo phim.

### Mọi tùy chọn

Bấm vào từng mục để mở.

<details>
<summary><b>Chọn kiểu video và phụ đề</b></summary>

- Đưa vào video **tiếng Anh hoặc tiếng Trung** (MP4, MOV, MKV, WebM), chọn tiếng gốc, nhận lại chính video đó bằng tiếng Việt. Chọn một trong ba loại lúc bắt đầu, đổi lại được khi xuất:
  - **Cả hai:** giọng Việt trên lời gốc nhỏ, kèm phụ đề.
  - **Vietsub:** giữ nguyên tiếng gốc, thêm phụ đề Việt. Mất khoảng một phần ba thời gian, vì không phải đọc.
  - **Lồng tiếng:** giọng Việt trên lời gốc nhỏ, không có phụ đề.
- Đổi loại thì ứng dụng chỉ làm phần còn thiếu, không chép lời hay dịch lại.
- Hình không bị cắt. Khi có giọng Việt, tệp chỉ có một luồng tiếng là bản tiếng Việt, vì Windows Media Player phát nhầm tiếng gốc khi có hai luồng.
- Mặc định phụ đề được **in vào hình** để luôn hiện khi đăng lên mạng; hình phải nén lại và không có tệp `.srt`. Chọn **Lớp rời** để giữ nguyên hình gốc, không nén lại, kèm tệp `.srt` bật tắt được.
- **Kiểu phụ đề:** chọn cỡ, màu, viền hoặc nền, và độ cao của phụ đề in vào hình. Video có phụ đề gốc in trong hình thì làm mờ hoặc phủ đen chỗ đó: bấm **Tìm chỗ phụ đề** để máy đặt vùng che, hoặc tự khoanh; phụ đề Việt nằm vào đó. Mặc định chỉ che khi phụ đề gốc hiện ra, muốn che từ đầu tới cuối thì chọn **Suốt video**. Hình xem trước luôn vẽ vùng che, kể cả ở khung không có phụ đề gốc.
- Video HDR in phụ đề thì được đổi về màu thường, để màu đúng ở mọi nơi. Chọn **Lớp rời** thì giữ nguyên HDR.
- Giữ lời gốc nhỏ ở dưới giọng Việt theo ba mức (mặc định là **Vừa**), hoặc bỏ hẳn. Nhạc và tiếng động luôn được giữ.

</details>

<details>
<summary><b>Lấy lời từ phụ đề có sẵn</b></summary>

- **Video có sẵn phụ đề** tiếng gốc thì chọn **Có, dùng luôn**: máy lấy phụ đề đi kèm tệp hoặc in trong hình rồi dịch, không nghe lời nói. Không tìm thấy thì máy tự nghe và báo khi duyệt. Video tiếng Anh cần tải thêm 31 MB cho việc này.
- **Có sẵn tệp `.srt` hoặc `.vtt`** thì khỏi phải nghe: tệp tiếng gốc thì máy chỉ dịch, tệp tiếng Việt thì máy chỉ đọc và ghi video. Thả tệp vào cửa sổ, ứng dụng tự nhận ra tiếng Việt hay tiếng gốc; tệp cùng tên nằm cạnh video cũng được tự tìm ra, kể cả khi thêm nhiều tập một lúc. Ghi chú như `[tiếng nhạc]` và tên người nói viết hoa như `ANNA:` được bỏ đi, còn lời Việt trong tệp không bị rút ngắn.

</details>

<details>
<summary><b>Tên riêng, xưng hô và phim tiếng Trung</b></summary>

- **Thêm cách xưng hô** (phim tiếng Trung) ghi sẵn câu dặn vào ghi chú cho máy dịch, ví dụ người bán gọi khách là "ngài". Nên ghi một cách hay gặp nhất, vì máy dễ dùng lẫn cho người khác; phần còn lại đổi khi duyệt.
- **Bộ tên đã lưu** giữ tên riêng và ghi chú để dùng cho video khác, ngoài phim đang làm.
- Với phim tiếng Trung, ghi trước tên người và từ chuyên môn bằng chữ Hán kèm tên Việt: máy nghe và dịch đều đúng hơn. Thêm tên sau khi đã chép lời thì mở **Tùy chọn**, mục **Nguồn lời**, chọn **Nghe lại**. Lỡ chọn nhầm tiếng gốc cũng đổi được ở đó. Cả hai cách đều làm mất lời đã sửa.

</details>

<details>
<summary><b>Duyệt bản dịch, chọn giọng và cảm xúc</b></summary>

- **Dừng để duyệt bản dịch** trước khi đọc hoặc ghi phụ đề: sửa câu Việt, hoặc sửa câu gốc máy nghe sai rồi dịch lại một lượt những câu đó. Câu có thể quá dài được đánh dấu. Bỏ chọn trước khi bắt đầu nếu muốn chạy một mạch.
- Trong lúc bạn duyệt, máy **đọc sẵn** giọng Việt. Duyệt xong chỉ đọc lại những câu bạn vừa sửa, nên có video nhanh hơn nhiều.
- Xem video với giọng Việt ngay trong ứng dụng, chuyển qua lại với tiếng gốc.
- Sửa lời từng câu ngay trong ô chữ (Enter để lưu và sang câu sau, Esc để bỏ chữ vừa gõ), nghe thử, tìm và thay, giữ tiếng gốc ở câu tùy chọn, dịch lại theo tên riêng và ghi chú xưng hô.
- Câu bạn bấm hoặc câu đang phát hiện cỡ lớn ngay dưới video: sửa lời, xem lại đoạn đó, nghe thử và đổi giọng tại chỗ. Enter ở đây cũng sang câu sau.
- **Cảm xúc từng câu:** chọn **Vui**, **Buồn** hoặc **Giận** cho câu cần nhấn, cạnh chỗ chọn giọng. Các câu khác vẫn đọc **Bình thường**. Cùng một cảm xúc, hợp giọng này có thể không hợp giọng khác, nên bấm **Nghe câu này** trước. Tạo lại video thì máy chỉ đọc lại những câu đã đổi.
- Có bản dịch chờ duyệt thì dải vàng ở đầu trang dẫn thẳng tới đó.
- Bấm **⋯** ở mỗi câu để sửa mốc giờ, tách làm hai, gộp với câu sau, hoặc chọn giọng riêng.
- **Theo nhân vật:** đánh dấu các câu của một nhân vật rồi chọn giọng, hoặc bấm **Đổi xưng hô** để đổi một lượt, ví dụ "ông" thành "chú". Xem trước được từng chỗ và có **Hoàn tác**. Giữ Shift để chọn cả đoạn. Ứng dụng chưa tự nhận ra ai đang nói.
- Lọc nhanh câu cần xem và câu đã rút gọn cho kịp hình.
- Bản dịch có từ vô nghĩa thì máy tự dịch lại câu đó. Vẫn còn thì câu nằm trong **Cần xem**, kèm từ bị nghi.

</details>

<details>
<summary><b>Phim bộ và hàng đợi</b></summary>

- **Trang của phim** có mọi tập theo số, và các lựa chọn dùng chung cho tập thêm sau: kiểu phụ đề, giọng, tên riêng, nơi lưu. Nút **⋯** ở mỗi tập để làm trước, đổi số tập, dọn tệp nặng hoặc xóa.
- Một tệp có hai tập thì ghi số là `7-8`, tập phụ thì `7.5`. Phim chia nhiều phần thì mỗi phần là một phim riêng.
- **Bỏ nhóm phim** đưa các tập về thành video riêng. **Xóa phim** xóa mọi tập; video gốc luôn còn.
- Những video không cùng một phim thì chọn **Các video riêng** và đặt tên từng cái.
- Trong hàng đợi, đổi thứ tự, tạm dừng và chạy tiếp lúc nào cũng được. Tập bị lỗi được bỏ qua kèm lý do, có nút **Thử lại**. Mở lại ứng dụng thì hàng đứng yên tới khi bấm **Chạy tiếp**.
- Duyệt một tập có tên riêng mới thì ứng dụng hỏi có dùng cho các tập chưa duyệt và tập thêm sau của phim đó không. Tập đã dịch được dịch lại, câu bạn đã sửa giữ nguyên.
- Bật **Chờ duyệt tập đầu rồi mới dịch các tập sau** khi phim chưa có bộ tên.

</details>

<details>
<summary><b>Xuất, kiểm tra và làm lại</b></summary>

- Thấy tiến độ theo phần trăm và thời gian còn lại; ở tab khác hay thu nhỏ ứng dụng vẫn thấy.
- Xong là có tệp ngay cạnh video gốc, tập phim thì trong thư mục con của phim, tên `… (tiếng Việt).mp4`, `… (vietsub).mp4` hoặc `… (lồng tiếng).mp4`, không ghi đè tệp có sẵn. Bấm để mở thư mục, xem video, hoặc lưu thêm bản ở nơi khác.
- **Tự kiểm video:** ghi xong, ứng dụng mở lại tệp và so với video gốc cùng tiếng đã trộn. Có chỗ khác lạ thì hiện mốc giờ để bạn xem, cả trong hàng đợi và trang của phim. Máy có thể báo nhầm: xem thấy ổn thì bấm **Đã xem, video ổn**.
- Mọi lựa chọn lúc đầu đều đổi lại được sau khi có video: bấm **Tùy chọn**, đổi, rồi bấm **Tạo lại video** ngay trong cửa sổ đó. Cuối cửa sổ ghi máy sẽ làm lại những bước nào và mất bao lâu:
  - **Video và phụ đề**, **Giọng đọc:** chỉ ghi lại video, hoặc đọc lại trước khi ghi.
  - **Bản dịch:** đổi loại video, tên riêng hay ghi chú thì **Dịch lại theo mục này** tự bật. Câu bạn tự sửa được giữ nguyên.
  - **Nguồn lời:** đổi tiếng gốc, nghe lại, dùng phụ đề trong video, hoặc dùng tệp `.srt`, `.vtt`. Mọi câu đã sửa sẽ mất, ứng dụng hỏi lại trước.
  - Bỏ chọn **Dừng để duyệt bản dịch** thì máy làm một mạch tới khi có video. **Chỉ lưu** giữ lựa chọn mà chưa tạo lại.
- Sửa lời, đổi giọng hay tùy chọn sau khi đã có video thì hiện nút **Tạo lại video**: AI chỉ đọc lại câu đã sửa, rồi ghi video mới. Mỗi lần được chọn **Lưu thành tệp mới** (bản cũ giữ nguyên) hoặc **Ghi đè bản cũ**.

</details>

<details>
<summary><b>Quản lý video đã làm</b></summary>

- Video mới bắt đầu với các tùy chọn của lần trước. Tiếng gốc và ô **Dừng để duyệt bản dịch** thì không, để không làm nhầm cả video.
- Dừng hoặc tắt ứng dụng lúc nào cũng được, lần sau làm tiếp.
- **Dọn tệp nặng** của bản đã xuất, lấy lại khoảng 75 đến 80% dung lượng mà vẫn sửa và xuất lại được.
- Tìm phim và video đã làm theo tên, hoặc lọc theo **Phim**, **Video lẻ**, **Chờ duyệt**, **Đang dở**, **Đã xong**.
- Mũi tên quay lại ở màn chuẩn bị đưa về trang đầu mà vẫn giữ video và lựa chọn. Bấm **Tiếp tục** để làm tiếp.
- Đổi tên video hoặc phim bằng bút chì: tệp ghi từ lúc đó dùng tên mới, tệp đã có giữ nguyên tên. Ký tự Windows không cho phép như `:` và `?` được bỏ khỏi tên tệp.
- Xóa bản lồng tiếng, có ô chọn chuyển cả video đã xuất vào Thùng rác. Video gốc không bao giờ bị xóa.

</details>

## Quản lý giọng

Chọn giọng cho video lồng tiếng, hoặc tạo giọng của riêng bạn. Bấm nút phát ở mỗi giọng để nghe thử, bấm ngôi sao để đưa vào **Yêu thích**.

![Danh sách giọng có sẵn với nút nghe thử](docs/images/quan-ly-giong.png)

- Xem mọi giọng ở một nơi: giọng bạn tạo và 33 giọng có sẵn. Tìm theo tên, lọc theo miền, nam nữ, phong cách, và nghe thử.
- **Yêu thích** đưa giọng lên đầu ở những nơi chọn giọng. **Ẩn** bỏ giọng có sẵn khỏi những nơi đó, hiện lại được bất cứ lúc nào.
- Bấm một giọng để xem chi tiết, rồi chọn dùng để đọc văn bản hoặc cho video lồng tiếng mới.

**Tạo giọng của riêng bạn**

1. Bấm **Tạo giọng**, rồi kéo tệp ghi âm vào.
2. Kéo vùng màu xanh tới đoạn nói rõ nhất, dài 3 đến 8 giây.
3. Đặt tên, xác nhận người có giọng đã đồng ý, rồi bấm **Tạo giọng**.

![Chọn đoạn mẫu trên sóng âm để tạo giọng](docs/images/tao-giong.png)

- Tạo giọng từ một đoạn mẫu dài 3 đến 8 giây, chọn ngay trên sóng âm.
- Nhận WAV, MP3, M4A, MP4, AAC, FLAC, OGG.
- Đổi tên mọi giọng; giọng có sẵn trả về tên gốc được. Chỉ giọng bạn tạo mới xóa được.
- Ứng dụng giữ thêm một bản của mỗi giọng bạn tạo. Nếu cài lại ở thư mục khác hoặc tệp giọng bị hỏng, giọng tự trở lại ở lần mở sau.

> Chỉ tạo giọng khi người có giọng nói đó đã đồng ý. Ứng dụng yêu cầu xác nhận điều này trước khi tạo.

## Các màn khác

### Text to Speech

Gõ, dán hoặc kéo tệp `.docx`, `.doc`, `.txt` vào, chọn giọng rồi bấm **Đọc** (`Ctrl+Enter`). Bấm **Lưu** để lấy tệp WAV.

![Gõ văn bản, chọn giọng Mai Anh rồi bấm Đọc](docs/images/doc-van-ban.gif)

- Đọc cả bài, phần bôi đen, hoặc từ con trỏ. Mỗi lần tối đa 200.000 ký tự, tốc độ từ 0,5× đến 2×.
- Tự đổi phông cũ `.VnTime` (TCVN3) sang Unicode. Phông VNI chỉ được cảnh báo.
- Bản nháp và mọi bản đọc được tự lưu. Xóa nhầm thì có **Hoàn tác**.

### Speech to Text

Kéo tệp ghi âm vào, ứng dụng chép ngay và chia theo mốc thời gian. Bấm vào câu sai để sửa, rồi **Sao chép** hoặc **Lưu tệp TXT**.

![Bản chép lời chia theo mốc thời gian](docs/images/chep-loi.png)

- Nhận WAV, MP3, M4A, MP4, AAC, FLAC, OGG.
- Hai bộ nhận dạng: **VietNote** chính xác hơn, nhất là khi lẫn tiếng Anh; **viet-asr** nhẹ hơn.
- Tự thêm dấu câu, viết hoa và đổi số đọc thành chữ số ("hai không hai lăm" → "2025").
- Mọi bản chép được tự lưu. Xóa bản chép không đụng tới tệp gốc.

### Dung lượng

Đánh dấu những mục không cần nữa rồi xóa, hoặc dọn tệp nặng của bản lồng tiếng.

![Danh sách những gì ứng dụng đã lưu và dung lượng của chúng](docs/images/dung-luong.png)

- Xem bản đọc, bản chép lời, bản lồng tiếng và video đã tải đang chiếm bao nhiêu, chọn nhiều mục để xóa hoặc dọn.
- Không tự xóa gì. Video đã tải được chuyển vào Thùng rác; video đã xuất không bị xóa từ đây.

### Cài đặt

- **Giao diện:** nền sáng, tối, hoặc theo Windows; cỡ chữ nhỏ, vừa, lớn; chuyển động mượt, giảm, hoặc theo Windows. Dùng Remote Desktop thì chọn **Mượt**, vì Windows thường tắt hiệu ứng khi đó.
- **Cách đọc:** dạy máy đọc tên riêng và từ viết tắt theo ý bạn, ví dụ `OpenAI` đọc là `Open Ây Ai`. Dùng chung cho Text to Speech lẫn VietSub và Thuyết Minh; văn bản và phụ đề giữ nguyên chữ gốc.
  - Bấm **Thêm từ** để thêm từ của bạn. Nghe so sánh hai cách đọc trước khi lưu. Vài từ có sẵn, bạn sửa, tắt hoặc trả về mặc định được.
  - Phân biệt chữ hoa và chữ thường, nên dòng `AI` không đụng tới chữ "ai".
  - Video đã lồng tiếng có nút đọc lại riêng những câu có từ vừa đổi.
- **Cập nhật:** xem bên dưới.

![Chọn nền sáng, tối và cỡ chữ](docs/images/giao-dien.png)

![Bảng dạy máy cách đọc tên riêng và từ viết tắt](docs/images/cach-doc.png)

### Cập nhật

Khi có bản mới, một khung nhỏ hiện ở góc dưới. Bấm **Cập nhật** để tải, rồi bấm **Khởi động lại để cập nhật**. Bấm **Đóng** thì lần mở sau ứng dụng nhắc lại.

![Khung báo bản mới ở góc dưới, cạnh nút trên thanh bên](docs/images/cap-nhat.png)

- Phần **Cập nhật** trong **Cài đặt** cho biết phiên bản của ứng dụng, bộ đọc và từng mô hình.
- Tự kiểm tra bản mới mỗi lần mở ứng dụng (có thể tắt) và báo ở góc dưới trái. Muốn kiểm tra ngay thì bấm **Kiểm tra cập nhật** ở thanh bên. Chỉ tải và cài khi bạn bấm đồng ý.
- Chỉ tải phần thay đổi. Bộ đọc mới không chạy được thì bản cũ được trả lại.
- Giọng đã tạo và văn bản đang nhập được giữ nguyên.

### Bố cục và phím tắt

- Mỗi màn có hai khung: nội dung ở bên trái, chi tiết và nút chính ở bên phải. Cửa sổ hẹp thì khung phải xếp vào cùng cột hoặc ẩn đi.
- Kéo vạch giữa hai khung để đổi bề rộng, bấm đúp để về mặc định. Dùng bàn phím: chọn vạch rồi nhấn mũi tên trái, phải.
- `Ctrl+B` thu gọn hoặc mở rộng thanh bên. `Ctrl+1` đến `Ctrl+6` chuyển màn, theo thứ tự trên thanh bên.
- Bấm lại mục đang mở ở thanh bên để về trang đầu của màn đó. Từ màn khác quay lại thì vẫn ở chỗ đang làm dở.

## Giới hạn

**Vietsub và lồng tiếng**

- Lồng tiếng: máy không biết ai đang nói nên xưng hô có thể sai, nhất là với phim tiếng Anh, hãy dùng **Đổi xưng hô** khi duyệt. Tên riêng có thể chép sai. Muốn nhiều giọng thì tự chọn giọng cho từng nhóm câu.
- Video tiếng Trung: chỉ tiếng phổ thông. Máy hay nhầm từ đồng âm, nhất là thuật ngữ; hãy ghi bảng tên và duyệt bản dịch. Phim có phụ đề Trung in sẵn thì đỡ nhầm hơn, nhưng chỉ đọc được phụ đề nằm ngang ở phần dưới hình. Chỗ phụ đề khác hẳn lời nghe được thì ứng dụng theo phụ đề, nên phim có phụ đề viết khác lời nói sẽ được dịch theo phụ đề. Chữ in trong hình không được dịch. Phụ đề Trung in sẵn thì che được khi chọn **In vào hình**.
- Dùng phụ đề trong video: lời nói không có phụ đề sẽ không được dịch, còn chữ chú thích nằm cùng chỗ với phụ đề thì bị dịch như lời nói. Chỉ đọc được chữ nằm ngang ở phần dưới hình. Với video tiếng Anh, đọc phụ đề in trong hình lâu hơn nghe.
- Che **Khi có chữ**: máy chỉ tìm phụ đề cùng tiếng gốc, ví dụ phim nói tiếng Anh mà in chữ Trung thì vùng che có mặt suốt video. Không tìm thấy phụ đề cũng vậy, và ứng dụng báo khi xong. Video chưa được đọc phụ đề thì xuất lâu hơn vì phải đọc hình trước. Chữ quá mờ có thể bị sót và lộ ra. Video tiếng Anh cần tải thêm mô hình đọc phụ đề.
- Tự kiểm video chỉ tìm chỗ hỏng khi ghi: hình bị cụt hoặc sai, tiếng bị mất, câu đọc bị sót. Nó không biết bản dịch hay giọng đọc có đúng không, và có thể bỏ sót chỗ hỏng rất ngắn: tiếng mất khoảng một giây, hình hỏng dưới nửa phút ở phim dài.
- Phụ đề có sẵn trong tệp MP4, MOV không được giữ khi chọn **Lồng tiếng** hoặc in phụ đề vào hình, vì trình phát sẽ tự bật nó.
- Bản lồng tiếng làm trước khi có tính năng xóa video chỉ hiện đường dẫn video, chưa có ô xóa, tới lần xuất kế tiếp.

**Phần còn lại**

- Mỗi lúc chỉ mở được một cửa sổ Speech Bee.
- Tệp Word: không đọc số thứ tự tự động, đầu trang, chân trang và chú thích. Không mở được tệp có mật khẩu hoặc từ Word 95 trở về trước.
- Chữ đã xóa khi theo dõi thay đổi có thể còn sót lại khi đọc tệp `.doc`.
- Chưa hủy được khi đang tạo giọng hoặc chép lời.
- Chép lời nạp cả tệp âm thanh vào RAM, khoảng 700 MB cho mỗi giờ ở 48 kHz.
- Dấu câu do VietNote thêm đôi khi sai, nhất là dấu phẩy.

## Lỗi thường gặp

| Hiện tượng | Cách xử lý |
|---|---|
| Báo "Máy này không in được phụ đề vào hình" | Cập nhật trình điều khiển của card NVIDIA, hoặc chọn phụ đề là **Lớp rời** |
| Tauri báo chưa cài Rust dù đã cài | Dùng `npm run tauri dev` thay vì gọi Tauri trực tiếp. Nguyên nhân thường là một mục trong PATH thừa dấu `"` |
| Khi đóng gói báo `Engine không phải ...` hoặc `Thiếu hoặc sai phiên bản` | Chạy lại `npm run download-ai` |
| Khi đóng gói báo thiếu thư viện Visual C++ | Cài Visual Studio Build Tools với phần C++ |
| Khi đóng gói báo `Máy mới cài sẽ thiếu thư viện` | Xem [hướng dẫn phát triển](docs/development-guide.md#bộ-cài-windows) |
| Màn chép lời báo "Chưa tải mô hình này" | Chạy lại script tải, hoặc kiểm tra `SPEECH_BEE_HOME` |

## Bắt đầu phát triển

### Cần có

| Công cụ | Ghi chú |
|---|---|
| Windows 10/11 x64 | Chưa kiểm tra trên macOS |
| Node.js 24 | Kèm npm |
| Rust | Bản ghi trong `rust-toolchain.toml`, rustup tự tải |
| Visual Studio Build Tools | Chọn phần phát triển C++ |

### Các bước

```bash
git clone https://github.com/vuminhieu/speech-bee.git
cd speech-bee
npm install
npm run download-ai   # engine và mô hình, khoảng 1 GB
npm run tauri dev
```

Lần biên dịch Rust đầu tiên mất vài phút. Script tải bỏ qua những tệp đã có, nên chạy lại được nếu đứt mạng.

## Các lệnh

| Lệnh | Việc |
|---|---|
| `npm run tauri dev` | Chạy ứng dụng khi phát triển |
| `npm run typecheck` | Kiểm tra kiểu TypeScript |
| `npm run build` | Kiểm tra kiểu và build giao diện |
| `npm run download-ai` | Tải hoặc nâng engine và mô hình theo đúng phiên bản đã ghim |
| `npm run download-dubbing` | Tải công cụ và mô hình lồng tiếng video cho mã nguồn, khoảng 14 GB. Thêm `-- --chinese` để tải cả phần tiếng Trung. Bản cài có nút tải trong app |
| `npm test` | Test script tải và phần tính toán của giao diện |
| `npm run check-updates` | Xem engine, mô hình có bản mới không |
| `npm run create-signing-key` | Tạo khóa ký bản cập nhật, chỉ chạy một lần |
| `npm run package` | Tạo bộ cài Windows trong `release/` |
| `npm run release` | Kiểm tra, đóng gói và đăng phiên bản trên `main` lên GitHub Releases. Thêm `-- --check` để chỉ kiểm tra |
| `cargo test --manifest-path src-tauri/Cargo.toml` | Chạy test Rust |

## Kiến trúc

```mermaid
flowchart LR
  UI["Giao diện<br/>React + TypeScript"] -->|Lệnh Tauri| Core["Phần lõi<br/>Rust"]
  Core -->|HTTP trên 127.0.0.1| TTS["vieneu.exe<br/>đọc và nhân bản giọng"]
  Core --> STT["sherpa-onnx<br/>VietNote hoặc viet-asr"]
  STT --> Text["Chữ số, dấu câu, viết hoa<br/>cho VietNote"]
  Core --> Doc["Lấy chữ từ<br/>.docx, .doc, .txt"]
  Core --> Dub["VietSub và Thuyết Minh"]
  Dub --> Tools["ffmpeg, llama-server<br/>tiến trình riêng"]
```

- **Đọc văn bản** chạy trong tiến trình riêng, chỉ nghe trên `127.0.0.1` với cổng và khóa ngẫu nhiên. Văn bản dài được đọc từng phần rồi ghép thành một tệp WAV.
- **Chép lời** chạy trong chính ứng dụng. Tệp dài được cắt ở chỗ im lặng nhất, mỗi đoạn tối đa 20 giây.

| Phần | Công nghệ |
|---|---|
| Khung ứng dụng | Tauri 2 |
| Giao diện | React 19, TypeScript, Vite, Tailwind CSS 4, shadcn/ui |
| Sóng âm | wavesurfer.js |
| Giọng nói | VieNeu-TTS v3 Turbo qua VieNeu-TTS-Rust 0.2.7 |
| Nhận dạng | sherpa-onnx 2.0.4 |
| Dấu câu | ONNX Runtime |

Chi tiết nằm trong [hướng dẫn phát triển](docs/development-guide.md).

## Cấu trúc thư mục

```text
├── src/                 Giao diện React
│   ├── screens/         Sáu màn hình: đọc, chép lời, lồng tiếng, giọng, dung lượng, cài đặt
│   ├── components/      Thành phần giao diện
│   ├── hooks/           Trạng thái và hành vi dùng chung
│   ├── lib/api.ts       Mọi lời gọi sang Rust
│   └── styles/theme.css Màu, font, nền sáng và tối
├── src-tauri/           Phần Rust, cấu hình Tauri và test
├── ai-components.json   Phiên bản engine và mô hình đang dùng
├── dubbing-components.json  Công cụ và mô hình lồng tiếng
├── dubbing-chinese-components.json  Phần chỉ video tiếng Trung cần
├── scripts/             Tải mô hình, kiểm tra bản mới, tạo khóa ký, đóng gói
├── samples/texts/       Văn bản mẫu
├── tools/stt-bench/     Công cụ so tốc độ và độ chính xác khi chép lời
└── docs/                Tài liệu phát triển, hình và video của README
```

Các thư mục sau chỉ có trên máy, không đưa lên Git: `engines/`, `models/`, `outputs/`, `release/`, `samples/voices/`, `samples/recordings/`.

## Cấu hình và dữ liệu

Ứng dụng chạy được ngay, không cần tệp `.env`.

| Biến môi trường | Tác dụng |
|---|---|
| `SPEECH_BEE_HOME` | Thư mục chứa `engines/` và `models/`. Nếu không đặt, ứng dụng tìm ở các thư mục phía trên tệp `.exe`, rồi tới thư mục dữ liệu của người dùng |
| `SPEECH_BEE_DOCUMENTS` | Chỉ dùng khi test: thư mục chứa tệp Word thật |

| Dữ liệu | Nơi lưu |
|---|---|
| Giọng đã tạo | `engines/vieneu/voices/`, thêm một bản trong `speech-bee.db` |
| Bản đọc | `%LOCALAPPDATA%\vn.speechbee.desktop\`: chữ trong `speech-bee.db`, âm thanh trong `readings\` |
| Bản chép lời | `speech-bee.db` ở cùng thư mục |
| Phim và tùy chọn chung của phim, cài đặt, bảng cách đọc, bộ tên, giọng yêu thích, giọng ẩn, tên mới của giọng có sẵn | `speech-bee.db` ở cùng thư mục |
| Bản lồng tiếng | `%LOCALAPPDATA%\vn.speechbee.desktop\dubbing\`, khoảng 4 GB cho phim 100 phút. Xóa hoặc dọn trong màn **VietSub và Thuyết Minh** hay **Dung lượng** |
| Nhật ký lỗi | `%LOCALAPPDATA%\vn.speechbee.desktop\logs\app.log`. Chỉ nằm trên máy, có thể chứa đường dẫn tệp |
| Bản nháp đang nhập | Bộ nhớ cục bộ của ứng dụng |
| Âm thanh nghe thử | Thư mục cache, bị xóa ở lần mở sau |

> Khi gỡ cài đặt, ô xóa dữ liệu ứng dụng sẽ xóa cả thư mục `vn.speechbee.desktop`, gồm bản đọc, bản chép lời, bản lồng tiếng, bảng cách đọc, bộ tên và bản giữ thêm của các giọng đã tạo. Đừng chọn ô đó nếu còn cần chúng.

## Kiểm thử

```bash
# Test nhanh, không cần mô hình
cargo test --manifest-path src-tauri/Cargo.toml

# Thêm test dùng engine, mô hình và công cụ đã tải bằng cả hai lệnh download
cargo test --manifest-path src-tauri/Cargo.toml -- --include-ignored --skip real_

# In ra chữ lấy được từ các tệp Word thật
SPEECH_BEE_DOCUMENTS=/duong/dan/thu-muc cargo test --manifest-path src-tauri/Cargo.toml --lib -- --ignored --nocapture real_documents
```

Giao diện chưa có test tự động, trừ phần tính toán trong `src/lib/` (`npm test`). Khi sửa giao diện, chạy `npm run typecheck` rồi thử trong ứng dụng.

## Đóng gói và ra bản mới

1. Tăng `version` trong `package.json`, `package-lock.json`, `src-tauri/tauri.conf.json`, `src-tauri/Cargo.toml` và `src-tauri/Cargo.lock`, rồi thêm mục cùng tên vào [nội dung phát hành](docs/release-notes.md).
2. Gộp vào `main` qua pull request.
3. Trên `main`, chạy `npm run release`.

Chỉ cần bộ cài để dùng thử thì chạy `npm run package`.

Lần đầu phải tạo khóa ký. Xem [hướng dẫn phát triển](docs/development-guide.md#phát-hành-và-khóa-ký).

Cài đè lên bản cũ vẫn giữ các giọng đã tạo và dữ liệu đã lưu.

## Giấy phép và nguồn

Mã nguồn của Speech Bee chưa có giấy phép phát hành. Các thành phần chính của bên thứ ba:

| Thành phần | Giấy phép |
|---|---|
| [VieNeu-TTS-Rust](https://github.com/vuisme/VieNeu-TTS-Rust) | Apache-2.0 |
| [VieNeu-TTS v3 Turbo](https://huggingface.co/pnnbao-ump/VieNeu-TTS-v3-Turbo) | Apache-2.0 |
| [vietnote-asr](https://github.com/kaisye/vietnote-asr), nguồn của `src-tauri/src/vietnote_text/` | Apache-2.0 |
| [Mô hình VietNote 78M](https://huggingface.co/Kaisye/VietNote-Zipformer-78M-Streaming) | **CC BY-NC-SA 4.0, không dùng cho mục đích thương mại** |
| [viet-asr](https://huggingface.co/coflar-ai/viet-asr) | Apache-2.0 |
| [Hy-MT3-30B-A3B](https://huggingface.co/tencent/Hy-MT3-30B-A3B-GGUF), dịch lời | Apache-2.0 |
| [llama.cpp](https://github.com/ggml-org/llama.cpp) | MIT |
| [Parakeet TDT 0.6B v2](https://huggingface.co/nvidia/parakeet-tdt-0.6b-v2) của NVIDIA, chép lời tiếng Anh | CC BY 4.0 |
| [Qwen3-ASR 0.6B](https://huggingface.co/Qwen/Qwen3-ASR-0.6B), chép lời tiếng Trung | Apache-2.0 |
| [PP-OCRv6 small](https://huggingface.co/PaddlePaddle/PP-OCRv6_small_rec_onnx), đọc phụ đề in trong hình | Apache-2.0 |
| [forced-alignment-chinese](https://github.com/lars76/forced-alignment-chinese), mốc thời gian tiếng Trung | MIT |
| [Silero VAD](https://github.com/snakers4/silero-vad), tìm chỗ có tiếng nói | MIT |
| [ffmpeg](https://ffmpeg.org), chạy ở tiến trình riêng | GPL-3.0 |
| UVR-MDX-NET Inst HQ 3, tách lời | **Không rõ, chỉ dùng nội bộ** |

Bộ cài có kèm mô hình VietNote, nên cũng chỉ được chia sẻ cho mục đích phi thương mại.
