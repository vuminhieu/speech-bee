# Nội dung các bản phát hành

Người dùng đọc mục của phiên bản mới trong **Cài đặt**, phần **Cập nhật**, nên viết ngắn và không dùng định dạng Markdown bên trong mục.

## 0.17.1

- Sửa lỗi hiếm có thể làm mất chữ khi đóng ứng dụng đúng lúc đang lưu. Lưu xong câu đang sửa rồi mới bấm cập nhật.
- Nâng cấp bộ xử lý video (ffmpeg) để vá một số lỗ hổng bảo mật. Sau khi cập nhật, màn VietSub và Thuyết Minh cần tải khoảng 252 MB rồi mới mở; video đang làm và các mô hình đã tải vẫn còn nguyên.
- Máy dùng card NVIDIA cần cập nhật trình điều khiển (driver) từ bản 610 trở lên để in phụ đề vào hình bằng card; card GTX 900 và GTX 10 sẽ nén bằng CPU nên in phụ đề chậm hơn. Màu video HDR khi in phụ đề có thể hơi khác trước.
- Cài đè bằng bộ cài đầy đủ không còn hỏi gỡ bản cũ, giữ nguyên công cụ và mô hình đã tải, và dùng luôn thư mục cài cũ (không đổi được thư mục khi cài đè).
- Nếu bộ cài báo lỗi khi mở tập tin để ghi, hãy chờ vài giây rồi bấm Thử lại, đừng bấm Bỏ qua.
- Nếu cần lùi về bản cũ bằng bộ cài của bản trước, hãy chọn Không gỡ cài đặt để không bị xóa công cụ và mô hình đã tải.

## 0.17.0

- Xuất video gọn trong một cửa sổ: chọn kiểu video, chỗ lưu, rồi lưu thành tệp mới hoặc ghi đè bản cũ. Chỉ ghi đè được khi bản cũ chưa bị ai sửa.
- Ứng dụng bị tắt khi đang xuất thì lần mở sau có nút Làm tiếp.
- Tìm và thay cho xem trước từng chỗ, tìm được cả trong lời gốc, và có Hoàn tác.
- Khung xem video có thanh tua, âm lượng, tốc độ và phím tắt. Phụ đề in vào hình được xem trước đúng cỡ, màu và vị trí.
- Chọn tiếng gốc và nơi lấy lời ở cùng một chỗ. Ứng dụng điền sẵn lựa chọn của lần trước.
- Đóng hoặc cập nhật ứng dụng khi đang sửa câu thì chữ được lưu trước. Không lưu được thì ứng dụng hỏi bạn.
- Đã sửa: đổi giọng hoặc cảm xúc không còn bị mất ở lần đầu; Tìm và Thay và Đổi xưng hô không còn làm mất bản dịch đầy đủ của câu đã rút gọn; dán chữ rất dài vào ô Tìm không còn làm trắng cửa sổ.
- Lỗi đã biết, rất hiếm: nếu một câu lưu lỗi ở ô này, bạn sửa lại câu đó ở ô kia rồi đóng ứng dụng ngay lúc đang lưu, chữ cũ có thể còn lại. Bản sau sẽ sửa.
- Quay về 0.16.0 vẫn mở được video đã làm. Nếu lần xuất cuối bị ngắt giữa chừng thì bản 0.16.0 không có nút Làm tiếp.

## 0.16.0

- Làm vietsub và lồng tiếng được trên máy có card AMD. Phần này còn thử nghiệm: chưa được chạy thử trọn vẹn trên máy có card AMD rời.
- Card đồ họa chỉ cần từ 6 GB bộ nhớ, trước đây là 12 GB. RAM vẫn cần 32 GB. Card dưới 11 GB dịch chậm khoảng 2 lần, và thời gian dự kiến đã tính thêm phần này.
- Không có bộ nén của card NVIDIA thì máy in phụ đề vào hình bằng CPU.
- Card đồ họa bị lỗi khi đang dịch hoặc tách lời thì máy tự làm tiếp bằng CPU, chậm hơn nhưng không phải làm lại từ đầu. Dịch bằng CPU cần 14 GB RAM trống.
- Phụ đề Nhật và Trung không có dấu chấm nhưng có dấu hỏi không còn bị gộp nhiều câu thành một.
- Máy có card NVIDIA 12 GB vẫn chạy như trước.

## 0.15.0

- Làm vietsub và lồng tiếng cho video tiếng Nhật: chọn Tiếng Nhật ở bước đầu. Lần đầu ứng dụng mời tải thêm khoảng 650 MB. Chỉ làm video tiếng Anh, tiếng Trung thì không phải tải.
- Nên ghi tên nhân vật bằng chữ Nhật kèm cách viết bạn muốn, ví dụ Haibara và 灰原, để cả phim dịch thống nhất. Muốn giữ chữ senpai thì ghi senpai và 先輩.
- Dùng được phụ đề tiếng Nhật có sẵn: tệp .srt, phụ đề đi kèm video, và chữ nằm ngang in trong hình.
- Phần tiếng Nhật còn mới, mới thử trên một tập anime và hai phim cũ. Hãy xem kỹ xưng hô khi duyệt. Lời bài hát thường vô nghĩa, bấm Chọn câu để xóa cả đoạn.
- Tệp phụ đề Nhật và Trung kiểu cũ không còn bị nhận nhầm là tiếng Việt.
- Nếu quay về bản cũ hơn, ứng dụng không mở được các video tiếng Nhật đã làm.

## 0.14.1

- Dùng phụ đề có sẵn trong hình: logo TikTok và tên kênh không còn bị đọc thành câu. Câu có nhắc tới TikTok vẫn giữ.
- Vùng che phụ đề gốc không còn hiện ra chỉ vì logo TikTok. Nút Tìm chỗ phụ đề cũng khoanh sát hơn.
- Video đã làm từ trước: câu cũ giữ nguyên, bấm thùng rác để xóa câu chỉ có logo. Lần tạo lại video tới, máy có thể đọc lại hình một lần nên lâu hơn.
- Logo của nền tảng khác, như Douyin hay CapCut, chưa được bỏ.

## 0.14.0

- Xóa câu không cần, ví dụ logo hay tên kênh bị đọc nhầm thành lời: bấm thùng rác ở câu đó. Câu đã xóa không được đọc và không có phụ đề, chỗ đó phát tiếng gốc.
- Xóa nhiều câu một lượt: bấm Chọn câu, đánh dấu rồi bấm Xóa. Giữ Shift để chọn cả đoạn.
- Lấy lại câu đã xóa bằng Hoàn tác, hoặc ở mục Đã xóa, kể cả sau khi tắt ứng dụng. Câu trở lại đủ lời, giọng và cảm xúc.
- Nút Theo nhân vật nay có tên Chọn câu, vẫn dùng để đổi giọng và xưng hô cho nhiều câu.
- Giữ Shift khi đang lọc thì chỉ chọn những câu đang hiện, không chọn cả câu bị ẩn như trước.
- Dùng được với video đã làm từ trước. Nếu quay về bản cũ rồi sửa tiếp, danh sách Đã xóa sẽ mất.

## 0.13.0

- Chọn cảm xúc cho từng câu lồng tiếng: Vui, Buồn hoặc Giận. Ô Cảm xúc nằm cạnh ô Giọng, dưới video, và trong nút ba chấm của mỗi câu.
- Câu không chọn thì vẫn đọc Bình thường, y như trước. Máy không tự gán cảm xúc.
- Cùng một cảm xúc, hợp giọng này có thể không hợp giọng khác. Bấm Nghe câu này trước khi dùng.
- Đổi cảm xúc rồi tạo lại video thì máy chỉ đọc lại những câu đã đổi. Dùng được cả với video đã làm từ trước.
- Cảm xúc còn là phần thử nghiệm của bộ đọc, nên các câu này có thể nghe khác đi khi bộ đọc lên bản mới.

## 0.12.0

- Che phụ đề gốc in sẵn trong hình: vùng che giờ chỉ hiện khi phụ đề gốc hiện ra, không còn mờ hay đen suốt phim. Muốn như cũ thì chọn Suốt video ở mục Che lúc nào.
- Nút Tìm chỗ phụ đề: máy tự đặt vùng che vào chỗ phụ đề gốc, không phải khoanh tay. Vẫn kéo chuột trên hình để sửa được.
- Không tìm thấy phụ đề ở vùng che thì vùng đó được che suốt video, và ứng dụng báo khi ghi xong.
- Máy chỉ tìm phụ đề cùng tiếng gốc của video. Chữ quá mờ có thể bị sót và lộ ra, gặp vậy thì chọn Suốt video.
- Video chưa được đọc phụ đề sẽ ghi lâu hơn một chút, vì máy phải đọc hình trước. Video tiếng Anh cần tải thêm khoảng 31 MB nếu bạn chưa tải.
- Video đã làm từ trước vẫn che suốt video. Muốn đổi thì mở Tùy chọn, mục Video và phụ đề, chọn Khi có chữ rồi tạo lại video.

## 0.11.0

- Chọn tiếng gốc xong, ứng dụng hỏi video có sẵn phụ đề tiếng đó không. Chọn Có, dùng luôn thì máy dịch thẳng từ phụ đề, không phải nghe lời nói nên không nghe nhầm. Dùng được cả phụ đề in trong hình lẫn phụ đề đi kèm tệp.
- Không tìm thấy phụ đề thì máy tự nghe như trước và báo cho bạn lúc duyệt.
- Phim tiếng Trung có phụ đề in sẵn mà bạn vẫn để máy nghe: ứng dụng dùng phụ đề đó để sửa chữ nghe nhầm. Câu đã sửa có dòng Máy nghe và nút Dùng lời nghe.
- Cần tải thêm khoảng 31 MB, bấm nút tải ở chỗ chọn tiếng gốc. Video tiếng Trung phải tải mới làm tiếp được. Video tiếng Anh chỉ cần khi dùng phụ đề trong video.
- Lời nói không có phụ đề sẽ không được dịch khi chọn Có, dùng luôn. Chữ chú thích nằm cùng chỗ với phụ đề thì bị dịch như lời nói.
- Tệp phụ đề .srt tiếng Trung không có dấu câu không còn bị gộp lời của nhiều người vào một câu.
- Video đã làm từ trước giữ nguyên. Muốn lấy lại lời thì mở Tùy chọn, mục Nguồn lời; lời đã sửa sẽ mất.

## 0.10.0

- Ghi video xong, ứng dụng tự mở lại tệp và so với video gốc cùng tiếng đã trộn. Chỗ nào khác lạ thì hiện mốc giờ để bạn xem: hình bị cụt hoặc sai, tiếng bị mất, câu đọc bị sót.
- Câu bị sót có nút Tới câu này để tới thẳng câu đó.
- Trong hàng đợi, danh sách và trang của phim, video cần xem lại hiện màu vàng. Để chạy qua đêm thì sáng ra biết ngay tập nào nên xem.
- Máy có thể báo nhầm. Xem thấy ổn thì bấm Đã xem, video ổn.
- Phần này không biết bản dịch hay giọng đọc có đúng không, và có thể bỏ sót chỗ hỏng rất ngắn. Video ghi từ trước không được kiểm lại.

## 0.9.1

- Câu được rút gọn cho kịp hình ít bị sai nghĩa hơn. Trước đây "không bán cho ông ấy" có lúc thành "không bán ông".
- Đổi lại, một số câu dài được đọc nhanh hơn một chút thay vì bị cắt ngắn.
- Video đã lồng tiếng từ trước giữ nguyên lời đọc cũ.

## 0.9.0

- Đổi xưng hô cho cả nhân vật: khi duyệt, bấm Theo nhân vật, chọn các câu, rồi Đổi xưng hô, ví dụ "ông" thành "chú". Xem trước được từng chỗ và có Hoàn tác.
- Nút Nhiều giọng nay có tên Theo nhân vật, vì dùng để đổi cả giọng lẫn xưng hô. Video chỉ có phụ đề cũng dùng được.
- Phim tiếng Trung có thêm nút Thêm cách xưng hô: ghi sẵn câu dặn cho máy dịch, ví dụ người bán gọi khách là "ngài". Nên ghi một cách hay gặp nhất, phần còn lại đổi khi duyệt.
- Bản dịch có từ vô nghĩa thì ứng dụng tự dịch lại câu đó. Câu vẫn chưa ổn nằm trong Cần xem, kèm từ bị nghi.
- Video đã dịch từ trước giữ nguyên. Muốn kiểm từ vô nghĩa thì dịch lại.

## 0.8.1

- Từ bản này, trước khi một bản mới thay đổi cách lưu dữ liệu, ứng dụng tự giữ lại một bản sao của danh sách đã lưu.
- Ứng dụng ghi nhật ký khi gặp lỗi hoặc bị tắt đột ngột, để dễ tìm nguyên nhân. Nhật ký chỉ nằm trên máy bạn, không gửi đi đâu.

## 0.8.0

- Đặt tên video ngay khi đưa vào. Tệp mới mang tên đó, video gốc không bao giờ bị đổi tên.
- Phim nhiều tập: chọn cả thư mục, ứng dụng tự nhận số tập và cho xem trước tên từng tệp, ví dụ Đường Về - Tập 01 (tiếng Việt).mp4. Tập nào không rõ số thì ứng dụng hỏi bạn.
- Mỗi phim có trang riêng: tiến độ từng tập, duyệt liên tiếp từ tập này sang tập sau, đổi tên cả phim, kể cả khi máy đang làm.
- Thêm tập mới vào phim cũ thì giọng, kiểu phụ đề và tên riêng có sẵn. Thả lại thư mục cũ, ứng dụng tự bỏ những tập đã có.
- Video mới của một phim nằm trong thư mục con, ví dụ Đường Về (tiếng Việt), cạnh các tập gốc.
- Hàng đợi và trang đầu gộp mỗi phim thành một dòng, một thẻ.
- Tên riêng dùng chung giữa các tập không còn lẫn sang phim khác trong hàng đợi.
- Video bạn đã đổi tên từ trước: lần tạo tệp mới sau sẽ dùng tên đó. Tệp đã có giữ nguyên tên.
- Sau khi lên bản này thì không quay về bản cũ được, vì danh sách đã lưu có thêm phần mới.

## 0.7.1

- Thả tệp phụ đề .srt, .vtt thẳng vào cửa sổ, riêng hoặc cùng với video. Ứng dụng tự nhận ra tiếng Việt hay tiếng gốc.
- Phụ đề có ghi chú tiếng động, nốt nhạc hoặc tên người nói viết hoa thì các phần đó không còn bị đọc thành lời. Chữ sau dấu < không còn bị mất.
- Lời Việt trong tệp phụ đề của bạn được giữ nguyên, không bị rút ngắn.
- Nhiều giọng: gán giọng cho một nhân vật xong, các câu đó tự bỏ chọn, nên giọng của nhân vật sau không còn đè lên.
- Câu ngắn trước đoạn im lặng không còn nằm quá lâu trên màn hình. Video đã chép lời từ trước giữ mốc giờ cũ.
- Thả cả thư mục thì ứng dụng báo tên những tệp và thư mục con bị bỏ qua.
- Bảng tùy chọn không còn bị cắt chữ khi bật che phụ đề gốc.

## 0.7.0

- Giao diện mới màu xanh, có nền trắng và nền xanh đêm. Màu vàng giờ chỉ báo việc đang chờ bạn hoặc cần xem lại.
- Chọn giọng bằng danh sách thẻ: thấy ngay miền, nam nữ, phong cách, và nghe thử hoặc gắn sao ngay trên mỗi giọng.
- Text to Speech có thanh đọc dưới bài: giọng đang dùng, tốc độ và nút Đọc nằm một chỗ. Bấm số tốc độ để chỉnh, bấm tên giọng để tới giọng đó trong danh sách.
- Sửa lời video: câu bạn bấm hoặc câu đang phát hiện cỡ lớn ngay dưới video. Sửa, xem lại đoạn, nghe thử và đổi giọng tại chỗ, Enter sang câu sau.
- Trang đầu của VietSub và Thuyết Minh có dải vàng dẫn thẳng tới bản dịch đang chờ duyệt.
- Biểu tượng ứng dụng mới.

## 0.6.3

- VietSub và Thuyết Minh có bố cục mới, nằm đầu thanh bên và mở sẵn khi vào ứng dụng. Phím tắt đổi theo: Ctrl+1 là VietSub và Thuyết Minh, Ctrl+2 là Text to Speech, Ctrl+3 là Speech to Text.
- Đổi cỡ, màu, nền của phụ đề là thấy ngay trên hình lớn. Mọi lựa chọn nằm một bên, mục nào đóng lại vẫn ghi bạn đang chọn gì.
- Lọc video đã làm theo Chờ duyệt, Đang dở, Đã xong. Có nhiều video thì tìm được theo tên.
- Quay về trang đầu hay mở video khác thì video đang chuẩn bị vẫn còn, bấm Tiếp tục để làm tiếp.
- Tên riêng và ghi chú được xóa sau mỗi video. Làm phim bộ thì lưu thành Bộ tên để dùng lại.

## 0.6.2

- Tùy chọn của video đã làm có đủ như lúc đầu: đổi kiểu phụ đề, giọng, tên riêng, tiếng gốc hay tệp phụ đề, rồi bấm Tạo lại video ngay trong cửa sổ đó.
- Cuối cửa sổ ghi rõ máy sẽ làm lại những bước nào và mất bao lâu. Chỉ phần cần thiết được làm lại, chọn lưu tệp mới hoặc ghi đè.
- Đổi loại video, tên riêng hay ghi chú thì ứng dụng tự đề nghị dịch lại. Muốn làm một mạch thì tắt Dừng để duyệt bản dịch.
- Các tùy chọn được chia nhóm dễ tìm hơn, và nút Kiểu chữ luôn hiện khi chọn In vào hình.

## 0.6.1

- Làm phim bộ: chọn nhiều tập hoặc kéo cả thư mục vào, máy làm lần lượt trong Hàng đợi, để chạy qua đêm được. Duyệt tập này trong khi tập khác đang chạy.
- Trong lúc bạn duyệt, máy đọc sẵn giọng Việt, nên duyệt xong có video nhanh hơn nhiều. Tên riêng ghi ở một tập dùng được cho các tập chưa duyệt.
- Chọn cỡ, màu, nền và vị trí của phụ đề in vào hình, có xem trước. Che được phụ đề có sẵn trong hình bằng cách làm mờ hoặc phủ đen.
- Dùng tệp phụ đề .srt, .vtt có sẵn thay cho bước nghe, hoặc cả bước dịch nếu tệp là tiếng Việt.
- Nhiều giọng trong một video: đánh dấu các câu của một nhân vật rồi chọn giọng. Sửa được mốc giờ, tách và gộp câu ở nút ba chấm.
- Sau khi lên bản này thì không quay về bản cũ được, vì danh sách đã lưu có thêm phần mới.

## 0.4.7

- Video HDR in phụ đề không còn bị bạc màu: màu được đổi về màu thường để xem đúng ở mọi nơi. Muốn giữ HDR thì chọn Lớp rời.
- Máy không in được phụ đề vào hình thì ứng dụng báo ngay từ đầu, không phải sau khi đã dịch và đọc xong cả phim.
- Lời nhắc trước khi tải phần lồng tiếng ghi rõ cần card NVIDIA.

## 0.4.6

- VietSub và Thuyết Minh: lưu tên riêng và ghi chú thành Bộ tên, rồi dùng lại cho các tập sau của cùng một phim.
- Video mới bắt đầu với các tùy chọn của lần trước.
- Giọng bạn tạo được giữ thêm một bản, tự trở lại nếu tệp giọng bị mất hoặc hỏng.

## 0.4.5

- Bấm lại mục đang mở ở thanh bên để về trang đầu của màn đó: VietSub và Thuyết Minh, Speech to Text, Quản lý giọng.
- Từ màn khác quay lại thì vẫn ở chỗ đang làm dở.

## 0.4.4

- VietSub và Thuyết Minh: câu sửa được nằm trong ô chữ có hình bút chì, dễ nhận ra hơn.
- Enter lưu và sang câu sau, Esc bỏ chữ vừa gõ, Shift+Enter xuống dòng.
- Lưu xong có dấu tích. Câu bạn đã sửa có bút chì màu vàng.
- Nút nghe thử và giữ tiếng gốc luôn hiện, dưới mốc giờ của từng câu.

## 0.4.3

- Sửa lời sau khi đã có video thì hiện nút Tạo lại video: AI chỉ đọc lại những câu bạn đã sửa, rồi ghi video mới.
- Mỗi lần tạo lại, bạn chọn lưu thành tệp mới và giữ bản cũ, hoặc ghi đè bản cũ.
- Đổi giọng đọc hay tùy chọn khác cũng tạo lại được bằng nút này.

## 0.4.2

- Ba màn có tên mới: Text to Speech, Speech to Text, VietSub và Thuyết Minh.
- Thanh bên và lúc chuyển màn chuyển động êm hơn. Dùng Remote Desktop thì vào Cài đặt, phần Giao diện, chọn Chuyển động là Mượt.
- Video mới mặc định in phụ đề vào hình và để lời gốc ở mức Vừa. Vẫn đổi được cho từng video.

## 0.4.1

- Nút Kiểm tra cập nhật ngay ở thanh bên, phía trên Cài đặt.
- Mỗi lần mở, ứng dụng tự xem có bản mới không và báo ở góc dưới trái để bạn cài hoặc đóng. Tắt được trong Cài đặt.

## 0.4.0

- Lồng tiếng và vietsub cho video tiếng Trung: đưa video vào rồi chọn Tiếng Anh hoặc Tiếng Trung. Lần đầu làm tiếng Trung cần tải thêm khoảng 1 GB.
- Ghi trước tên riêng bằng chữ Hán để máy nghe và dịch đúng hơn.
- Các màn chia hai khung rộng hơn, kéo vạch giữa để đổi cỡ. Thu gọn được thanh bên.
- Đổi được cỡ chữ trong Cài đặt.
- Sửa lỗi dấu câu khi chép lời bằng VietNote sau khi dùng viet-asr.

## 0.3.1

- Lồng tiếng video dùng được ở bản cài: mở màn Lồng tiếng video, bấm Tải và cài một lần. Cần tải khoảng 14 GB, tạm dừng và tải tiếp được.
- Nên có card NVIDIA 12 GB và 32 GB RAM. Máy yếu hơn sẽ được báo trước khi tải.

## 0.3.0

- Màn Quản lý giọng: xem giọng bạn tạo và 33 giọng có sẵn ở một nơi, tìm, lọc, nghe thử, yêu thích, đổi tên, ẩn giọng có sẵn.
- Tự lưu bản đọc và bản chép lời để mở lại sau. Sửa được câu máy nghe sai.
- Màn Cài đặt: nền sáng hoặc tối, và bảng cách đọc để dạy máy đọc tên riêng, từ viết tắt.
- Màn Dung lượng: xem và xóa những gì ứng dụng đã lưu.
- Giao diện mới.
- Màn Lồng tiếng video từ tiếng Anh sang tiếng Việt. Bộ cài chưa kèm công cụ và mô hình cho phần này, nên hiện chỉ chạy được từ mã nguồn.

## 0.2.0

- Thêm màn Cập nhật: kiểm tra và cài bản mới của ứng dụng, bộ đọc và mô hình.
- Bộ đọc mới v0.2.7.
- Cửa sổ mở rộng hết màn hình, vẫn thấy thanh tác vụ.
