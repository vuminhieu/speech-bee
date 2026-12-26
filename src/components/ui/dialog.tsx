import * as React from "react"
import { XIcon } from "@phosphor-icons/react"
import { cn } from "cn"
import { Dialog as DialogPrimitive } from "radix-ui"

import { Button } from "@/components/ui/button"

const Dialog = DialogPrimitive.Root
const DialogDescription = DialogPrimitive.Description

function DialogContent({
  className,
  bodyClassName,
  title,
  children,
  ...props
}: Omit<React.ComponentProps<typeof DialogPrimitive.Content>, "title"> & { title: string; bodyClassName?: string }) {
  // Opened by a button elsewhere, which gets the focus back.
  const opener = React.useRef(document.activeElement)
  return (
    <DialogPrimitive.Portal>
      <DialogPrimitive.Overlay className="fixed inset-0 z-50 bg-black/45 backdrop-blur-[3px] duration-200 data-open:animate-in data-open:fade-in-0 data-closed:animate-out data-closed:fade-out-0" />
      <DialogPrimitive.Content
        className={cn(
          "bg-popover text-popover-foreground studio-elevated fixed top-1/2 left-1/2 z-50 flex max-h-[calc(100%-2rem)] w-full max-w-lg -translate-x-1/2 -translate-y-1/2 flex-col rounded-2xl border outline-none duration-200 data-open:animate-in data-open:fade-in-0 data-open:zoom-in-95 data-closed:animate-out data-closed:fade-out-0 data-closed:zoom-out-95",
          className
        )}
        onOpenAutoFocus={(event) => {
          // A field with `autoFocus` already has it. Such a dialog was just mounted, so what is remembered from then is right.
          const inside = event.currentTarget instanceof Node && event.currentTarget.contains(document.activeElement)
          if (!inside) opener.current = document.activeElement
        }}
        onCloseAutoFocus={(event) => {
          event.preventDefault()
          if (opener.current instanceof HTMLElement) opener.current.focus()
        }}
        {...props}
      >
        <div className="flex items-center justify-between border-b px-5 py-3.5">
          <DialogPrimitive.Title className="font-heading text-lg font-semibold tracking-tight">{title}</DialogPrimitive.Title>
          <DialogPrimitive.Close asChild>
            <Button variant="ghost" size="icon" aria-label="Đóng">
              <XIcon />
            </Button>
          </DialogPrimitive.Close>
        </div>
        <div className={cn("min-h-0 overflow-y-auto px-5 py-4", bodyClassName)}>{children}</div>
      </DialogPrimitive.Content>
    </DialogPrimitive.Portal>
  )
}

export { Dialog, DialogContent, DialogDescription }
