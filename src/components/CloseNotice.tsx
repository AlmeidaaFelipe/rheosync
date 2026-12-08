import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { Modal } from "./Modal";
import { Button } from "./ui/Button";
import { useT } from "../i18n";

/** Aviso da primeira vez que fechar a janela a manda para a bandeja. */
export function CloseNotice() {
  const t = useT();
  const [open, setOpen] = useState(false);

  useEffect(() => {
    const unlisten = listen("close-notice", () => setOpen(true));
    return () => void unlisten.then((stop) => stop()).catch(() => {});
  }, []);

  const acknowledge = () => {
    setOpen(false);
    invoke("ack_close_notice").catch(() => {});
  };

  return (
    <Modal open={open} onClose={acknowledge} title="Rheosync">
      <p className="mb-md text-[14px] text-text-muted">{t("closeNotice.text")}</p>
      <div className="flex justify-end">
        <Button onClick={acknowledge}>{t("common.continue")}</Button>
      </div>
    </Modal>
  );
}
