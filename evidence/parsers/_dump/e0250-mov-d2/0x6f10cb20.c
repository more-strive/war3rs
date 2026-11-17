
void FUN_6f10cb20(int param_1)

{
  undefined4 uVar1;
  undefined4 *puVar2;
  undefined4 *puVar3;
  int in_ECX;
  undefined4 *puVar4;
  undefined4 local_28;
  undefined4 local_24 [6];
  undefined1 local_c [4];
  int local_8;
  
  local_8 = in_ECX;
  uVar1 = FUN_6f10d790(local_c);
  puVar2 = (undefined4 *)FUN_6f0527e0(uVar1);
  puVar3 = (undefined4 *)FUN_6f0527e0(uVar1);
  puVar4 = (undefined4 *)(in_ECX + 0x78);
  local_28 = *puVar3;
  local_24[0] = *puVar2;
  FUN_6f0529d0(local_24);
  FUN_6f0529d0(&local_28);
  puVar2 = (undefined4 *)FUN_6f0529d0(param_1 + 4);
  puVar3 = (undefined4 *)FUN_6f0529d0(param_1);
  uVar1 = *puVar2;
  *puVar4 = *puVar3;
  *(undefined4 *)(in_ECX + 0x7c) = uVar1;
  FUN_6f10d7e0();
  FUN_6f10cc20(local_8 + 0x90,puVar4);
  FUN_6f10cce0(local_8 + 0x90,puVar4);
  return;
}

