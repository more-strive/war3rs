
void FUN_6f3681c0(void)

{
  int iVar1;
  int in_ECX;
  
  FUN_6f185450();
  FUN_6f185450();
  if (*(int *)(in_ECX + 0x354) != 0) {
    FUN_6f185450();
  }
  *(undefined4 *)(in_ECX + 0x664) = 0xffffffff;
  *(undefined4 *)(in_ECX + 0x660) = 0xffffffff;
  iVar1 = *(int *)(in_ECX + 0x31c);
  if (*(int *)(in_ECX + 0x300) != -1) {
    FUN_6f76f550();
  }
  if (((*(int *)(in_ECX + 0x358) != 0) && (*(int *)(in_ECX + 0x354) != 0)) &&
     (*(int *)(in_ECX + 0x35c) != 0)) {
    FUN_6f363020(0,0,1,0);
  }
  FUN_6f363020(1,1,2,iVar1);
  FUN_6f363020(0xd,1,2,iVar1);
  FUN_6f139800();
  FUN_6f363020(0x13,1,2,iVar1);
  FUN_6f363020(9,1,2,iVar1);
  FUN_6f363020(2,1,2,iVar1);
  FUN_6f363020(3,1,2,iVar1);
  FUN_6f363020(8,1,2,iVar1);
  if (*(int *)(in_ECX + 0x324) != 0) {
    FUN_6f363020(0x11,1,2,iVar1);
  }
  FUN_6f363020(0xe,2,4,iVar1);
  FUN_6f363020(5,2,4,iVar1);
  FUN_6f363020(10,2,4,iVar1);
  if (*(int *)(in_ECX + 0x300) != -1) {
    FUN_6f3621e0(1);
    FUN_6f363020(0xc,2,4,iVar1);
  }
  FUN_6f363020(0xb,2,4,iVar1);
  FUN_6f139800();
  if (*(int *)(in_ECX + 0x300) != -1) {
    FUN_6f3621e0(0);
  }
  FUN_6f363020(4,1,2,iVar1);
  FUN_6f363020(7,1,2,iVar1);
  FUN_6f363020(6,1,2,iVar1);
  FUN_6f363020(0x14,2,4,iVar1);
  if (iVar1 == 0) {
    FUN_6f363020(0xf,0xffffffff,0xffffffff,0);
    FUN_6f363020(0x12,2,4,0);
    FUN_6f363020(0x15,0xffffffff,0xffffffff,0);
  }
  iVar1 = *(int *)(in_ECX + 0x664);
  if (iVar1 != -1) {
    FUN_6f0a2800(iVar1,iVar1);
    *(undefined4 *)(in_ECX + 0x664) = 0xffffffff;
  }
  if (*(int *)(in_ECX + 0x660) != -1) {
    FUN_6f363350(*(int *)(in_ECX + 0x660),0);
    *(undefined4 *)(in_ECX + 0x660) = 0xffffffff;
  }
  FUN_6f3accf0();
  return;
}

