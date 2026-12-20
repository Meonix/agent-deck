import { fireEvent, within } from "@testing-library/react";
import { labels } from "../labels";

export const nameField = (chooser: HTMLElement) => within(chooser).getByRole("textbox", { name: labels.sessionName });
export const openButton = (chooser: HTMLElement) => within(chooser).getByRole("button", { name: labels.openSession });

/** Types `name` in the open Session Chooser and chooses "Mở". */
export function startSession(chooser: HTMLElement, name = "Fix login") {
  fireEvent.change(nameField(chooser), { target: { value: name } });
  fireEvent.click(openButton(chooser));
}
