import * as React from "react"
import { cn } from "cn"
import { DropdownMenu as MenuPrimitive } from "radix-ui"

/** Not modal, so that an entry can open a dialog. */
function DropdownMenu(props: React.ComponentProps<typeof MenuPrimitive.Root>) {
  return <MenuPrimitive.Root modal={false} {...props} />
}

const DropdownMenuTrigger = MenuPrimitive.Trigger

function DropdownMenuContent({ className, ...props }: React.ComponentProps<typeof MenuPrimitive.Content>) {
  return (
    <MenuPrimitive.Portal>
      <MenuPrimitive.Content
        align="end"
        sideOffset={4}
        collisionPadding={8}
        className={cn(
          "bg-popover text-popover-foreground studio-elevated z-50 min-w-52 rounded-xl border p-1 outline-none duration-150 data-open:animate-in data-open:fade-in-0 data-open:zoom-in-95",
          className
        )}
        {...props}
      />
    </MenuPrimitive.Portal>
  )
}

function DropdownMenuItem({ className, destructive = false, ...props }: React.ComponentProps<typeof MenuPrimitive.Item> & { destructive?: boolean }) {
  return (
    <MenuPrimitive.Item
      className={cn(
        "data-highlighted:bg-muted flex cursor-pointer items-center gap-2.5 rounded-lg px-2.5 py-1.5 text-sm outline-none select-none data-disabled:cursor-default data-disabled:opacity-50 [&_svg]:size-4 [&_svg]:shrink-0",
        destructive && "text-destructive data-highlighted:bg-destructive/12",
        className
      )}
      {...props}
    />
  )
}

function DropdownMenuSeparator() {
  return <MenuPrimitive.Separator className="bg-border -mx-1 my-1 h-px" />
}

export { DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuSeparator, DropdownMenuTrigger }
