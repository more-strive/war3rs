
void FUN_6f40a5e0(void)

{
  undefined4 uVar1;
  int *in_ECX;
  undefined1 *puVar2;
  undefined4 uVar3;
  undefined4 uVar4;
  undefined4 uVar5;
  int local_c;
  undefined1 local_8 [4];
  
  local_c = in_ECX[0xc];
  if (local_c == 0) {
    local_c = FUN_6f038ae0();
  }
  FUN_6f0434f0();
  FUN_6f0434f0();
  FUN_6f40a6d0();
  (**(code **)(*in_ECX + 0x348))(local_8);
  (**(code **)(*in_ECX + 0x344))();
  FUN_6f668890();
  uVar5 = 0;
  uVar4 = 0;
  uVar3 = 0;
  puVar2 = local_8;
  FUN_6f669fc0(puVar2,0,0,0);
  FUN_6f053b90();
  FUN_6f0527e0(puVar2);
  uVar1 = FUN_6f052f30();
  FUN_6f23db10(uVar1,uVar3,uVar4,uVar5);
  uVar5 = 0;
  uVar4 = 0;
  uVar3 = 0;
  puVar2 = local_8;
  FUN_6f671320(puVar2,0,0,0);
  FUN_6f053b90();
  FUN_6f0527e0(puVar2);
  uVar1 = FUN_6f052f30();
  FUN_6f23db50(uVar1,uVar3,uVar4,uVar5);
  (**(code **)(*in_ECX + 0x358))(local_c,0);
  FUN_6f652940();
  *(uint *)(local_c + 0x5c) = *(uint *)(local_c + 0x5c) & 0xfdffffff;
  return;
}

