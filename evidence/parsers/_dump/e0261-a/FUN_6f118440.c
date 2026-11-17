
int FUN_6f118440(void)

{
  int iVar1;
  undefined4 *puVar2;
  undefined4 *puVar3;
  int iVar4;
  int *in_ECX;
  uint uVar5;
  undefined1 local_20 [8];
  undefined4 local_18;
  undefined4 local_14;
  undefined1 local_10 [4];
  int *local_c;
  int local_8;
  
  local_c = in_ECX;
  iVar1 = FUN_6f118740();
  if (iVar1 != 0) {
    (**(code **)(*in_ECX + 0x10))(0);
    return 0;
  }
  FUN_6f1163a0(local_10,&local_8);
  if (local_8 != 0) {
    FUN_6f1164b0();
    return -1;
  }
  FUN_6f1186c0(local_20);
  puVar2 = (undefined4 *)FUN_6f0529d0(in_ECX + 0x3b);
  puVar3 = (undefined4 *)FUN_6f0529d0(in_ECX + 0x3a);
  iVar1 = 0;
  local_18 = *puVar3;
  local_14 = *puVar2;
  uVar5 = 0;
  do {
    iVar4 = FUN_6f118500(uVar5,&local_18);
    if (iVar4 != 0) {
      iVar1 = iVar1 + 1;
    }
    uVar5 = uVar5 + 1;
  } while (uVar5 < 0xc);
  FUN_6f1164b0();
  (**(code **)(*local_c + 0x10))(0);
  return iVar1;
}

