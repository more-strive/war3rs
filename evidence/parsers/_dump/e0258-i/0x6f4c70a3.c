
void FUN_6f4c7090(int param_1)

{
  int iVar1;
  int iVar2;
  int in_ECX;
  
  iVar1 = FUN_6f46f440(0x41676c64,0,0,1,1);
  if (iVar1 != 0) {
    iVar2 = *(int *)(in_ECX + 0x30);
    if (iVar2 == 0) {
      iVar2 = FUN_6f038ae0();
    }
    FUN_6f5dbbb0();
    FUN_6f4d0770(iVar2);
    *(undefined4 *)(in_ECX + 0x6c) = *(undefined4 *)(iVar1 + 0x6c);
    FUN_6f635580(in_ECX,1);
    if (param_1 != 0) {
      iVar1 = FUN_6f037350();
      if (iVar1 != 0) {
        iVar2 = 0;
        if (*(int *)(iVar1 + 0xc) == 0x2b61676c) {
          iVar2 = iVar1;
        }
        if (iVar2 != 0) {
          *(undefined4 *)(in_ECX + 0x84) = *(undefined4 *)(iVar2 + 0x14);
          *(undefined4 *)(in_ECX + 0x88) = *(undefined4 *)(iVar2 + 0x18);
          FUN_6f6338e0(0xffffffff,0xffffffff);
          return;
        }
      }
    }
    *(undefined4 *)(in_ECX + 0x88) = 0xffffffff;
    *(undefined4 *)(in_ECX + 0x84) = 0xffffffff;
    FUN_6f6338e0(0xffffffff,0xffffffff);
  }
  return;
}

