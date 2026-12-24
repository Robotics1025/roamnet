"use client";

import Swal from "sweetalert2";

function baseOptions() {
  return {
    background: "var(--dlg)",
    color: "var(--text)",
    confirmButtonColor: "#e95420",
    cancelButtonColor: "#ffffff26",
    showCloseButton: true,
    customClass: {
      popup: "roamnet-swal-popup",
      confirmButton: "btn fill",
      cancelButton: "btn",
    },
    buttonsStyling: false,
  };
}

export function notifySuccess(title: string, text?: string) {
  return Swal.fire({
    ...baseOptions(),
    icon: "success",
    iconColor: "#0e8420",
    title,
    text,
    timer: 2400,
    timerProgressBar: true,
    showConfirmButton: false,
  });
}

export function notifyError(title: string, text?: string) {
  return Swal.fire({
    ...baseOptions(),
    icon: "error",
    iconColor: "#c7162b",
    title,
    text,
    confirmButtonText: "OK",
  });
}

export async function notifyConfirm(title: string, text?: string, confirmText = "Confirm"): Promise<boolean> {
  const result = await Swal.fire({
    ...baseOptions(),
    icon: "warning",
    iconColor: "#f99b11",
    title,
    text,
    showCancelButton: true,
    confirmButtonText: confirmText,
    cancelButtonText: "Cancel",
  });
  return result.isConfirmed;
}

export function sendSystemPush(title: string, body: string) {
  if (typeof window === "undefined" || !("Notification" in window)) return;
  if (Notification.permission !== "granted") return;
  try {
    new Notification(title, {
      body,
      icon: "/roamnet-logo.jpg",
    });
  } catch {
    // Ignore browser notification errors in restricted contexts.
  }
}
