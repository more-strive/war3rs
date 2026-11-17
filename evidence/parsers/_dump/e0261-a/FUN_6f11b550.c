
undefined4 FUN_6f11b550(void)

{
  int iVar1;
  undefined4 *puVar2;
  undefined4 *puVar3;
  uint uVar4;
  int in_EDX;
  undefined4 local_18;
  undefined4 local_14;
  
  if ((*(code **)(in_EDX + 0x24) != (code *)0x0) &&
     (iVar1 = (**(code **)(in_EDX + 0x24))(), iVar1 == 0)) {
    return 0;
  }
  puVar2 = (undefined4 *)FUN_6f0527e0(in_EDX + 4);
  puVar3 = (undefined4 *)FUN_6f0527e0(in_EDX + 4);
  local_18 = *puVar3;
  local_14 = *puVar2;
  uVar4 = FUN_6f10f060(*(undefined4 *)(in_EDX + 0x14),in_EDX + 0x18,&local_18,
                       *(undefined4 *)(in_EDX + 0xc),*(undefined4 *)(in_EDX + 0x10),1);
  if (*(uint *)(in_EDX + 8) < uVar4) {
    return 0;
  }
  return 1;
}

