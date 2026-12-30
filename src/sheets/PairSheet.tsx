import { isDesktop } from "../window";
import { GuestPair } from "./GuestPair";
import { HostPair } from "./HostPair";

export function PairSheet() {
  return isDesktop ? <HostPair /> : <GuestPair />;
}
