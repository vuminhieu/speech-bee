---
phase: 3
title: "Giao diện trang giấy"
status: completed
priority: P1
dependencies: [1, 2]
---

# Giai đoạn 3: Giao diện trang giấy

## Mục tiêu

Form theo bố cục A trong báo cáo thiết kế. Khi làm, dùng `ui-ux-pro-max` và `frontend-design` để rà soát.

Hành vi văn bản dài: [báo cáo bổ sung](../reports/brainstorm-261224-1058-doc-import-long-text-editing-report.md), ưu tiên khi khác nhau.

## Thành phần

| Tệp | Việc |
|---|---|
| `src/components/text-sheet.tsx` (mới) | Khung giấy: thanh Mở tệp, Dán, Xóa, Mở rộng; nhãn tên tệp; ô nhập; vùng thả; lỗi mở tệp; cảnh báo phông cũ |
| `src/components/speech-controls.tsx` (mới) | Số ký tự và thời lượng ước tính, tốc độ, nút Đọc; khi đang đọc thì là tiến độ và Hủy |
| `src/components/honeycomb-progress.tsx` (mới) | Dãy ô lục giác, tối đa 24 ô |
| `src/hooks/use-file-drop.ts` (mới) | Tách từ `audio-file-picker.tsx`, cả hai dùng chung |
| `src/lib/speech-estimate.ts` (mới) | Ước tính thời lượng và thời gian còn lại |
| `src/screens/speak-screen.tsx` | Giữ trạng thái, ghép các phần |
| `src/components/audio-file-picker.tsx` | Dùng hook chung, hành vi không đổi |
| `src/components/take-list.tsx` | Cắt ngắn `title` và `aria-label` khi văn bản dài |
| `src-tauri/tauri.conf.json`, `src-tauri/src/lib.rs` | Tạo cửa sổ bằng `WebviewWindowBuilder::from_config(..).enable_clipboard_access()` với `"create": false` |

Lý do dòng cuối: cửa sổ tạo từ config không bật quyền clipboard, nên `navigator.clipboard.readText()` có thể bật hộp hỏi quyền. Cách này không cần thêm plugin.

## Hành vi

- **Mở tệp, thả tệp:** thay văn bản, toast "Đã mở bao-cao.docx" kèm Hoàn tác nếu trước đó có chữ. Hoàn tác trả cả chữ lẫn nhãn tên tệp. Thả nhiều tệp: mở tệp đầu dùng được và nói rõ chỉ mở một tệp.
- **Đang đọc:** vẫn sửa chữ và mở tệp được; bản đọc dùng văn bản lúc bấm Đọc.
- **Dán:** chèn tại con trỏ bằng `document.execCommand("insertText")` để Ctrl+Z vẫn chạy.
- **Xóa:** có Hoàn tác, đưa con trỏ về ô nhập; tắt khi ô trống.
- **Mở rộng:** nút có `aria-pressed`; danh sách còn một hàng để mở lại, trình phát vẫn hiện. Tự mở rộng khi mở tệp, dán hoặc khôi phục nháp từ ~1.500 ký tự, không tự đổi khi đang gõ.
- **Đọc phần chọn / từ con trỏ:** nhãn nút, số ký tự, Ctrl+Enter theo vùng chọn; từ con trỏ thì bắt đầu ở đầu câu.
- **Giới hạn 200.000 ký tự mỗi lần đọc**, kiểm tra ở UI và Rust.
- **Nháp:** `localStorage`, ghi sau 0,5 giây ngừng gõ, tối đa 1 triệu ký tự.
- **Ước tính:** `ký tự / 17 / tốc độ`, chỉ hiện từ ~200 ký tự, luôn có chữ "khoảng".
- **Tiến độ:** chỉ hiện khi có từ hai phần. "Phần 12/63, còn khoảng 4 phút", tính từ tốc độ thật sau phần đầu. `role="progressbar"`; vùng `aria-live` chỉ báo ở mốc 25%, không báo từng phần.
- **Hủy:** nút đổi thành "Đang hủy…" cho tới khi phần hiện tại xong; văn bản giữ nguyên, không báo lỗi.
- Hàng điều khiển giữ nguyên chiều cao khi đổi giữa Đọc và tiến độ.

## Hình thức

- Tờ giấy: `bg-popover`, viền `--input`, `focus-within` viền `--ring`, bo `rounded-xl`, không đổ bóng. Chữ `text-lg`, tối đa ~70 ký tự mỗi dòng.
- Nút công cụ `ghost`, biểu tượng Phosphor kèm chữ. Chỉ Đọc dùng màu mật ong.
- Ô tổ ong đầy bằng `--primary`, ô trống `--muted` có viền đủ 3:1; đổi màu 200 ms.
- Ô trống: "Gõ, dán, hoặc thả tệp Word hay .txt vào đây".

## Các bước

1. Tách `use-file-drop`, kiểm tra lại màn Chép lời và Giọng của tôi.
2. Dựng `text-sheet`, nối `read_document`.
3. Dựng `speech-controls`, `honeycomb-progress`, nối tiến độ và Hủy.
4. Mở rộng, cửa sổ thấp (`short:`), bật clipboard.
5. Typecheck, build, chạy kịch bản trình duyệt với backend giả lập, chia song song.

## Hoàn thành khi

- [x] Mọi hành vi trên có kiểm tra trong Chrome headless, gồm hoàn tác và hủy
- [ ] Các kiểm tra cũ của danh sách bản đọc, chép lời, tạo giọng vẫn đạt (đã kiểm thả tệp ở Chép lời; chưa chạy lại màn tạo giọng)
- [x] Xem ảnh chụp sáng/tối ở 1180×780 và 1080×620, trạng thái trống, có tệp, đang thả, đang đọc, lỗi
- [x] Tương phản đo được: chữ 4,5:1, viền và ô đã đầy 3:1 (ô trống nhạt hơn, số phần ghi bằng chữ)
- [x] Mỗi tệp giao diện dưới 200 dòng

## Rủi ro

- Cửa sổ thấp thiếu chỗ cho cả thanh công cụ lẫn danh sách: vẫn phải thấy ít nhất 3 bản đọc, nếu không thì thu gọn thanh công cụ còn biểu tượng có nhãn.
- Đổi cách tạo cửa sổ có thể mất kích thước tối thiểu hoặc tiêu đề: so lại với config.
