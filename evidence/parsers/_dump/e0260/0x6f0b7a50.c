
void FUN_6f0b7a50(void)

{
  int iVar1;
  uint uVar2;
  undefined4 *in_ECX;
  int in_EDX;
  int iVar3;
  int iVar4;
  undefined **local_34;
  undefined4 local_30;
  undefined4 local_2c;
  undefined4 local_28;
  undefined4 local_24;
  undefined4 local_20;
  undefined4 local_1c;
  undefined4 local_18;
  uint local_14;
  void *local_10;
  undefined1 *puStack_c;
  undefined4 local_8;
  
  puStack_c = &LAB_6f8b5b88;
  local_10 = ExceptionList;
  uVar2 = DAT_6fb6a774 ^ (uint)&stack0xfffffffc;
  ExceptionList = &local_10;
  local_24 = *in_ECX;
  iVar3 = 0;
  local_20 = in_ECX[1];
  local_1c = in_ECX[2];
  local_18 = in_ECX[3];
  local_30 = 0;
  local_28 = 0;
  local_34 = CKeyEvent::vftable;
  iVar1 = *(int *)(in_EDX + 0x89c);
  iVar4 = 0;
  local_8 = 0;
  local_2c = 0x40060064;
  local_14 = uVar2;
  if (0 < iVar1) {
    do {
      if (iVar3 != 0) break;
      iVar3 = (**(code **)(*(int *)**(undefined4 **)(*(int *)(in_EDX + 0x894) + iVar4 * 4) + 0x44))
                        (&local_34,uVar2);
      iVar4 = iVar4 + 1;
    } while (iVar4 < iVar1);
  }
  ExceptionList = local_10;
  FUN_6f771125();
  return;
}

